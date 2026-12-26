#!/usr/bin/env python3
"""Hard-coded value audit for Rust and Luau.

Content, feel, look and setting values belong in data/**. This tool tokenizes production
Rust (crates/*/src, excluding test code) and Luau (data/gameplay, crates/*/src/**/*.luau)
and reports numeric literals, colour literals, user-visible strings and path/name strings.
Exceptions live in data/config/audit_allow.toml, each with a reason.

  audit-data.py --check            CI gate: exit 1 unless every file's multiset of (kind, value) violations equals
                                   data/config/audit_baseline.toml (swaps fail, line moves pass); an empty baseline means zero
  audit-data.py --strict           exit 1 on any violation, ignoring the baseline
  audit-data.py --update-baseline  rewrite the baseline from the current violation identities (only ever lowers it in review)
  audit-data.py --list [FILE]      print file:line:value:reason, optionally write to FILE
  audit-data.py --summary          counts per category and per crate
"""
from collections import Counter
from pathlib import Path
import fnmatch
import json
import re
import sys
import tomllib

ROOT = Path(__file__).resolve().parent.parent
ALLOW_PATH = ROOT / 'data/config/audit_allow.toml'
BASELINE_PATH = ROOT / 'data/config/audit_baseline.toml'
BASELINE_HEADER = '# Per-file violation identities (kind: value) for scripts/audit-data.py --check. The goal is an empty file.'
SUFFIX = r'(?:u8|u16|u32|u64|u128|usize|i8|i16|i32|i64|i128|isize|f32|f64)'
ident_start = re.compile(r'[A-Za-z_]')
word_re = re.compile(r'\w+')
num_re = re.compile(
    r'(?:0[xX][0-9a-fA-F_]+|0[bB][01_]+|0[oO][0-7_]+|\d[\d_]*(?:\.(?!\.)(?![A-Za-z_])[\d_]*)?(?:[eE][+-]?\d+)?)'
    r'(?:_?' + SUFFIX + r')?')
luau_num_re = re.compile(r'0[xX][0-9a-fA-F_]+|0[bB][01_]+|(?:\d[\d_]*\.?[\d_]*|\.\d[\d_]*)(?:[eE][+-]?\d+)?')


def load_allow():
    if not ALLOW_PATH.exists():
        return {'numbers': set(), 'rules': []}
    cfg = tomllib.loads(ALLOW_PATH.read_text(encoding='utf8'))
    return {
        'numbers': {str(n) for n in cfg.get('numbers', {}).get('values', [])},
        'rules': cfg.get('allow', []),
    }


def norm_number(raw):
    s = raw.replace('_', '')
    s = re.sub(SUFFIX + '$', '', s)
    try:
        if s.lower().startswith(('0x', '0b', '0o')):
            return str(int(s, 0))
        v = float(s)
        return str(int(v)) if v == int(v) else repr(v)
    except ValueError:
        return s


def tokenize_rust(text):
    """Return (kind, value, line) for numbers and strings in production Rust."""
    i, n, line = 0, len(text), 1
    out = []
    skip_depth = None
    depth = 0
    pending_test = False
    while i < n:
        c = text[i]
        if c == '\n':
            line += 1; i += 1; continue
        if c.isspace():
            i += 1; continue
        if text.startswith('//', i):
            j = text.find('\n', i)
            i = n if j < 0 else j
            continue
        if text.startswith('/*', i):
            j, d = i + 2, 1
            while j < n and d:
                if text.startswith('/*', j): d += 1; j += 2
                elif text.startswith('*/', j): d -= 1; j += 2
                else: j += 1
            line += text.count('\n', i, j); i = j
            continue
        if c == '#' and (text.startswith('#[', i) or text.startswith('#![', i)):
            j = text.find('[', i); d = 0
            start = j
            while j < n:
                if text[j] == '[': d += 1
                elif text[j] == ']':
                    d -= 1
                    if d == 0: break
                elif text[j] == '"':
                    j += 1
                    while j < n and text[j] != '"':
                        j += 2 if text[j] == '\\' else 1
                j += 1
            body = text[start:j + 1]
            if re.search(r'cfg\(\s*test\s*\)|cfg\(all\(test', body) or body.startswith('[test]'):
                pending_test = True
            line += text.count('\n', i, j + 1); i = j + 1
            continue
        raw = re.match(r'b?r(#*)"', text[i:i + 12])
        if raw:
            h = raw.group(1)
            end = text.find('"' + h, i + raw.end())
            end = n if end < 0 else end + 1 + len(h)
            if skip_depth is None and not pending_test:
                out.append(('str', text[i + raw.end():end - 1 - len(h)], line))
            line += text.count('\n', i, end); i = end
            continue
        if c == '"' or (c == 'b' and text.startswith('b"', i)):
            j = i + (2 if c == 'b' else 1)
            s = j
            while j < n and text[j] != '"':
                j += 2 if text[j] == '\\' else 1
            if skip_depth is None and not pending_test:
                out.append(('str', text[s:j], line))
            line += text.count('\n', i, j); i = j + 1
            continue
        if c == "'":
            m = re.match(r"'(?:\\[^']*|[^\\'])'", text[i:i + 14])
            if m:
                i += m.end(); continue
            i += 1
            continue
        if c.isdigit():
            m = num_re.match(text, i)
            tok = m.group(0)
            prev = text[i - 1] if i else ''
            if skip_depth is None and not pending_test and prev != '.':
                out.append(('num', tok, line))
            i += max(len(tok), 1)
            continue
        if ident_start.match(c):
            i = word_re.match(text, i).end()
            continue
        if c == '{':
            depth += 1
            if pending_test:
                skip_depth = depth if skip_depth is None else skip_depth
                pending_test = False
        elif c == '}':
            if skip_depth is not None and depth == skip_depth:
                skip_depth = None
            depth -= 1
        elif c == ';' and pending_test:
            pending_test = False
        i += 1
    return out


def tokenize_luau(text):
    i, n, line = 0, len(text), 1
    out = []
    while i < n:
        c = text[i]
        if c == '\n':
            line += 1; i += 1; continue
        if c.isspace():
            i += 1; continue
        if text.startswith('--', i):
            m = re.match(r'--\[(=*)\[', text[i:])
            if m:
                end = text.find(']' + m.group(1) + ']', i)
                end = n if end < 0 else end + len(m.group(1)) + 2
                line += text.count('\n', i, end); i = end
            else:
                j = text.find('\n', i)
                i = n if j < 0 else j
            continue
        m = re.match(r'\[(=*)\[', text[i:])
        if m:
            end = text.find(']' + m.group(1) + ']', i)
            end = n if end < 0 else end + len(m.group(1)) + 2
            out.append(('str', text[i + m.end():end - len(m.group(1)) - 2], line))
            line += text.count('\n', i, end); i = end
            continue
        if c in '"\'`':
            j = i + 1
            while j < n and text[j] != c and text[j] != '\n':
                j += 2 if text[j] == '\\' else 1
            out.append(('str', text[i + 1:j], line))
            i = j + 1
            continue
        prev = text[i - 1] if i else ''
        if c.isdigit() or (c == '.' and i + 1 < n and text[i + 1].isdigit() and not (prev.isalnum() or prev in '_)]')):
            m = luau_num_re.match(text, i)
            tok = m.group(0)
            if tok.endswith('.') and text[m.end():m.end() + 1] == '.':
                tok = tok[:-1]
            if prev != '.' or text[i - 2:i] == '..':
                out.append(('num', tok, line))
            i += max(len(tok), 1)
            continue
        if ident_start.match(c):
            i = word_re.match(text, i).end()
            continue
        i += 1
    return out


HEX_COLOR = re.compile(r'^#(?:[0-9a-fA-F]{3,4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$')
WORDS = re.compile(r'[A-Za-z]{2,}')
FILE_EXT = re.compile(r'\.(?:png|jpe?g|hdr|r8|glb|gltf|obj|toml|json|luau|snplace|ttf|otf|wav|ogg|mp3|wgsl|svg)$', re.I)
SNAKE_OR_IDENT = re.compile(r'^[A-Za-z_][A-Za-z0-9_]*$')
FORMAT_ONLY = re.compile(r'^[\s{}:.\d<>^#?a-z_,()\[\]\\|/%+*=\-!$&@~`\'"]*$')


def classify_string(value, lang, api_names):
    """Return a reason if the string literal is a content/UI/path value, else None."""
    if value == '':
        return None
    if HEX_COLOR.match(value):
        return 'colour literal'
    if FILE_EXT.search(value) or value.startswith(('data/', './', '../')) or '://' in value:
        return 'path/asset name'
    if '/' in value and re.search(r'[A-Za-z]{2}', value) and ' ' not in value and not value.startswith(('/', '{')):
        return 'path/asset name'
    if ' ' in value.strip() and len(WORDS.findall(value)) >= 2 and not FORMAT_ONLY.match(value):
        return 'user-visible text'
    if re.match(r'^[A-Z][a-z]+(?:[A-Z][a-z0-9]+)+$', value) and value not in api_names:
        return 'instance/animation/service name'
    if lang == 'luau' and SNAKE_OR_IDENT.match(value) and len(value) > 1 and value not in api_names:
        return 'name/key string'
    if lang == 'rust' and re.match(r'^[A-Z][a-z]+(?: [A-Za-z]+)*$', value) and len(value) > 2 and value not in api_names:
        return 'user-visible text'
    return None


def scan_file(path, lang, allow, api_names):
    text = path.read_text(encoding='utf8')
    toks = tokenize_rust(text) if lang == 'rust' else tokenize_luau(text)
    rel = path.relative_to(ROOT).as_posix()
    found = []
    for kind, value, line in toks:
        if kind == 'num':
            if norm_number(value) in allow['numbers']:
                continue
            found.append((rel, line, value, 'numeric literal'))
        else:
            reason = classify_string(value, lang, api_names)
            if reason:
                found.append((rel, line, value, reason))
    return found


def match_rule(v, rules):
    for idx, r in enumerate(rules):
        if not fnmatch.fnmatch(v[0], r['file']):
            continue
        pat = r.get('value')
        if pat is not None and not re.fullmatch(pat, v[2]):
            continue
        if r.get('kind') is not None and r['kind'] != v[3]:
            continue
        if r.get('line') is not None and r['line'] != v[1]:
            continue
        return idx
    return None


def collect():
    allow = load_allow()
    api = set()
    for p in (ROOT / 'crates/sentez-reflection/src/classes').rglob('*.rs'):
        text = p.read_text(encoding='utf8')
        api.update(re.findall(r'(?:class!\(|enumeration!\()(\w+)', text))
        api.update(re.findall(r'^\s*(?:prop|fn|event|callback) "?(\w+)', text, re.M))
        for line in re.findall(r'datatype!\(([^)]*)\)', text):
            api.update(re.findall(r'\w+', line))
        for items in re.findall(r'enumeration!\(\w+ \{([^}]*)\}', text):
            api.update(re.findall(r'(\w+) =', items))
    files = []
    for p in sorted((ROOT / 'crates').glob('*/src/**/*.rs')):
        if 'tests' in p.parts or p.stem == 'tests' or p.stem.endswith('_tests'):
            continue
        files.append((p, 'rust'))
    for p in sorted([*(ROOT / 'crates').glob('*/src/**/*.luau'), *(ROOT / 'data').rglob('*.luau')]):
        files.append((p, 'luau'))
    violations, allowed_hits = [], []
    used = set()
    for p, lang in files:
        for v in scan_file(p, lang, allow, api):
            idx = match_rule(v, allow['rules'])
            if idx is None:
                violations.append(v)
            else:
                used.add(idx)
                allowed_hits.append(v)
    return violations, allowed_hits, allow, files, used


def identity_counts(violations):
    per_file = {}
    for f, _line, value, kind in violations:
        per_file.setdefault(f, Counter())[(kind, value)] += 1
    return per_file


def toml_string(s):
    out = json.dumps(s, ensure_ascii=False).replace('\x7f', '\\u007f')
    return out


def load_baseline():
    if not BASELINE_PATH.exists():
        return {}
    files = tomllib.loads(BASELINE_PATH.read_text(encoding='utf8')).get('violations', {})
    return {f: Counter(tuple(e.split(': ', 1)) for e in entries) for f, entries in files.items()}


def render_baseline(per_file):
    lines = [BASELINE_HEADER, '[violations]']
    for f in sorted(per_file):
        entries = sorted(f'{kind}: {value}' for (kind, value), n in per_file[f].items() for _ in range(n))
        lines.append(f'{toml_string(f)} = [')
        lines += [f'  {toml_string(e)},' for e in entries]
        lines.append(']')
    return '\n'.join(lines) + '\n'


def write_baseline(per_file):
    BASELINE_PATH.write_text(render_baseline(per_file), encoding='utf8')


def compare_baseline(current, baseline):
    worse, stale = {}, {}
    for f in sorted(set(current) | set(baseline)):
        cur, base = current.get(f, Counter()), baseline.get(f, Counter())
        if cur - base:
            worse[f] = cur - base
        if base - cur:
            stale[f] = base - cur
    return worse, stale


def main():
    violations, allowed_hits, allow, files, used = collect()
    per_file = identity_counts(violations)
    if '--update-baseline' in sys.argv:
        write_baseline(per_file)
    unused = [r for i, r in enumerate(allow['rules']) if i not in used]
    by_cat = Counter(v[3] for v in violations)
    parts = lambda f: f.split('/')[1] if f.startswith('crates/') else 'data'
    by_area = Counter(parts(v[0]) for v in violations)
    if '--list' in sys.argv:
        idx = sys.argv.index('--list')
        target = sys.argv[idx + 1] if idx + 1 < len(sys.argv) and not sys.argv[idx + 1].startswith('--') else None
        lines = [f'{f}:{l}:{v!r}:{why}' for f, l, v, why in sorted(violations)]
        if target:
            Path(target).write_text('\n'.join(lines) + '\n', encoding='utf8')
        else:
            print('\n'.join(lines))
    print(f'violations: {len(violations)}  allowlist rules: {len(allow["rules"])}  allowed hits: {len(allowed_hits)}  files: {len(files)}')
    if '--summary' in sys.argv or '--check' in sys.argv:
        print('by category:', dict(by_cat.most_common()))
        print('by area:', dict(by_area.most_common()))
    bad_reason = [r for r in allow['rules'] if not r.get('reason')]
    if '--check' in sys.argv:
        for r in unused:
            print('unused allowlist rule:', r.get('file'), r.get('value'), '-', r.get('reason'))
        if bad_reason:
            sys.exit(f'{len(bad_reason)} allowlist rules without a reason')
        baseline = load_baseline()
        worse, stale = compare_baseline(per_file, baseline)
        for f, extra in worse.items():
            for (kind, value), n in sorted(extra.items()):
                print(f'NEW hard-coded value: {f} {kind} {value!r} x{n} is not in the baseline')
        for f, gone in stale.items():
            for (kind, value), n in sorted(gone.items()):
                print(f'baseline is stale: {f} {kind} {value!r} x{n} is gone; run --update-baseline')
        print(f'baseline ceiling: {sum(sum(c.values()) for c in baseline.values())} violations in {len(baseline)} files')
        if worse or stale or unused:
            sys.exit(1)
    if '--strict' in sys.argv and (violations or unused):
        sys.exit(1)


if __name__ == '__main__':
    main()

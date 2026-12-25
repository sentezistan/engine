#!/usr/bin/env python3
"""Fixture tests for audit-data.py tokenizers and classifier."""
from collections import Counter
import importlib.util
import re
from pathlib import Path

spec = importlib.util.spec_from_file_location('audit', Path(__file__).with_name('audit-data.py'))
audit = importlib.util.module_from_spec(spec)
spec.loader.exec_module(audit)

rust = '''
fn f() { let a = 0.35; let b = x[1] + 2; let c = "Hello world"; let d = "data/a.png"; let e = 0x10u32; }
#[cfg(test)]
mod tests { fn t() { let z = 999; let s = "Test only text"; } }
// 12345 "ignored comment"
fn g() { let h = 7.5f32; let i = 'x'; let j = tuple.3; }
'''
toks = audit.tokenize_rust(rust)
nums = [v for k, v, _ in toks if k == 'num']
strs = [v for k, v, _ in toks if k == 'str']
assert '0.35' in nums and '7.5f32' in nums and '0x10u32' in nums, nums
assert '999' not in nums and '12345' not in nums and '3' not in nums, nums
assert 'Test only text' not in strs and 'Hello world' in strs, strs
assert audit.norm_number('1.0') == '1' and audit.norm_number('0x10u32') == '16'
luau = '''local a = 0.5 -- 77
local b = "Idle_Loop" local c = x.y.z local d = 3 .. "k" local e = {1, 22}
--[[ 99 ]] local f = .25
'''
ltoks = audit.tokenize_luau(luau)
lnums = [v for k, v, _ in ltoks if k == 'num']
assert lnums == ['0.5', '3', '1', '22', '.25'], lnums
assert '77' not in lnums and '99' not in lnums
api = {'Players'}
assert audit.classify_string('Hello world', 'rust', api) == 'user-visible text'
assert audit.classify_string('#ff00aa', 'rust', api) == 'colour literal'
assert audit.classify_string('textures/a.png', 'rust', api) == 'path/asset name'
assert audit.classify_string('Players', 'luau', api) is None
assert audit.classify_string('idle_loop', 'luau', api) == 'name/key string'
assert audit.match_rule(('a/b.rs', 3, 'x', 'numeric literal'), [{'file': 'a/*.rs', 'value': 'x'}]) == 0
assert audit.match_rule(('a/b.rs', 3, 'y', 'numeric literal'), [{'file': 'a/*.rs', 'value': 'x'}]) is None
def idents(*vs):
    return audit.identity_counts([(f, line, value, kind) for f, line, value, kind in vs])


base = idents(('a.rs', 1, '0.5', 'numeric literal'), ('a.rs', 9, 'Hello world', 'user-visible text'), ('b.rs', 2, '7', 'numeric literal'))
moved = idents(('a.rs', 40, '0.5', 'numeric literal'), ('a.rs', 3, 'Hello world', 'user-visible text'), ('b.rs', 70, '7', 'numeric literal'))
assert audit.compare_baseline(moved, base) == ({}, {}), 'moving lines must be accepted'
swapped = idents(('a.rs', 1, '0.9', 'numeric literal'), ('a.rs', 9, 'Hello world', 'user-visible text'), ('b.rs', 2, '7', 'numeric literal'))
worse, stale = audit.compare_baseline(swapped, base)
assert list(worse['a.rs']) == [('numeric literal', '0.9')] and list(stale['a.rs']) == [('numeric literal', '0.5')], (worse, stale)
retyped = idents(('a.rs', 1, '0.5', 'user-visible text'), ('a.rs', 9, 'Hello world', 'user-visible text'), ('b.rs', 2, '7', 'numeric literal'))
assert all(audit.compare_baseline(retyped, base)), 'a kind change is a swap'
moved_file = idents(('a.rs', 1, '0.5', 'numeric literal'), ('a.rs', 9, 'Hello world', 'user-visible text'), ('c.rs', 2, '7', 'numeric literal'))
assert all(audit.compare_baseline(moved_file, base)), 'moving a value to another file is a swap'
dup = idents(('a.rs', 1, '0.5', 'numeric literal'), ('a.rs', 2, '0.5', 'numeric literal'), ('a.rs', 9, 'Hello world', 'user-visible text'), ('b.rs', 2, '7', 'numeric literal'))
worse, stale = audit.compare_baseline(dup, base)
assert worse['a.rs'][('numeric literal', '0.5')] == 1 and not stale, 'an extra copy of an allowed value is new'
less = idents(('a.rs', 9, 'Hello world', 'user-visible text'), ('b.rs', 2, '7', 'numeric literal'))
worse, stale = audit.compare_baseline(less, base)
assert not worse and stale['a.rs'][('numeric literal', '0.5')] == 1, 'a removed value makes the baseline stale'
odd = idents(('a.rs', 1, 'say \\"hi\\"\\n\\tcol: \\u00e9 \\x7f', 'user-visible text'), ('a.rs', 2, 'say \\"hi\\"\\n\\tcol: \\u00e9 \\x7f', 'user-visible text'), ('b.rs', 3, '1', 'numeric literal'))
import tomllib
parsed = tomllib.loads(audit.render_baseline(odd))['violations']
assert {f: Counter(tuple(e.split(': ', 1)) for e in es) for f, es in parsed.items()} == odd, parsed

root = Path(__file__).resolve().parent.parent
doc_paths = re.findall(r'`((?:data|crates|docs|tools|scripts)/[^`\s<>*]+)`', (root / 'AGENTS.md').read_text(encoding='utf8'))
assert 'crates/sentez-luau/src/gameplay/motion.rs' in doc_paths and 'data/characters/default/movement.toml' in doc_paths, doc_paths
missing = [d for d in doc_paths if not (root / d).exists()]
assert not missing, f'AGENTS.md names paths that do not exist: {missing}'
# The class-definition exemption covers declarations only: no functions, impls, consts or control flow.
for definitions in (root / 'crates/sentez-reflection/src/classes').glob('*.rs'):
    logic = re.findall(r'^\s*(?:pub(?:\([a-z]+\))?\s+)?(?:const|impl|struct|let|if|match|for|while)\b.*|^\s*(?:pub(?:\([a-z]+\))?\s+)?fn\s+\w+\s*(?:<[^>]*>)?\([^)]*\)\s*(?:->[^\[;]*)?\{', definitions.read_text(encoding='utf8'), re.M)
    assert not logic, f'{definitions.name} holds more than definitions: {logic[:3]}'
print('audit tokenizer tests passed')

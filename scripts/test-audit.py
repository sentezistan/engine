#!/usr/bin/env python3
"""Fixture tests for audit-data.py tokenizers and classifier."""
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
root = Path(__file__).resolve().parent.parent
doc_paths = re.findall(r'`((?:data|crates|docs|tools|scripts)/[^`\s<>*]+)`', (root / 'AGENTS.md').read_text(encoding='utf8'))
assert 'crates/sentez-luau/src/gameplay/motion.rs' in doc_paths and 'data/characters/default/movement.toml' in doc_paths, doc_paths
missing = [d for d in doc_paths if not (root / d).exists()]
assert not missing, f'AGENTS.md names paths that do not exist: {missing}'
print('audit tokenizer tests passed')

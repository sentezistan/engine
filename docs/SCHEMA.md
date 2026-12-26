# Sentez schema

The class / property / enum / member schema is code: `crates/sentez-reflection/src/classes/`. There are no schema
data files, and no build, test or runtime path reads a Roblox API dump. Design and syntax: `docs/CLASS-SYSTEM.md`.

| File | Content |
|---|---|
| `classes/{core,parts,joints,gui,effects,services,characters,scripting,other}.rs` | one `class!` per supported class |
| `classes/enums.rs` | one `enumeration!` per `Enum.*` table |
| `classes/datatypes.rs` | datatype, tag and datatype-member names used by scripts and engine code |
| `schema.rs` | definition types, macros and default-value constructors (`d::…`) |

Supported today: 299 classes, 3242 members, 271 enums (1629 items). A class is listed when code, data, templates,
examples, tests or the Explorer icon table name it, when it is an ancestor of one, or when it belongs to a family
such a name stands for (values, constraints, UI, parts, lights, effects, body movers). Members that scripts can
never reach (Roblox-only security) and that are neither saved nor loaded are not listed.

## Members

* Property: value type, Properties panel group, tags, read and write security, `save` / `load`, default. Read-only is
  the `ReadOnly` tag; panel visibility is read security plus the `Hidden` / `NotBrowsable` / `Deprecated` tags.
* `fn` / `callback`: parameters (with defaults), return type. `event`: parameters.

A default is the property's zero value unless written with `=`; a class that differs from its ancestor adds a
`default Name = …;` line. These are code, not settings: the audit exempts only `classes/*.rs`, and
`scripts/test-audit.py` rejects functions, impls, constants and control flow there.

Panel order and category order are data in `data/config/studio/properties.toml`; class icons are in
`data/theme/class_icons.toml`.

## Files from other versions

A loaded place or model may name classes or properties that are not defined. They are kept
(`Instance::preserved`) and written back on save, with a warning; `Instance.new` for such a class raises an error.
Studio treats the warning like any other load warning and does not overwrite the source file (save a copy).

## Consumers

`sentez-reflection` (`ClassDb`), `sentez-types/build.rs` (generates `names::*`), `scripts/audit-data.py`.

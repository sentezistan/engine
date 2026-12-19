# Sentez schema

The class / property / enum / member schema is a Sentez-owned data set in `data/schema/`.
No build, test or runtime path reads a Roblox API dump.

| File | Content |
|---|---|
| `classes.json` | `version`, `classes[]`: `name`, `superclass`, `tags`, `members[]` |
| `enums.json` | `enums[]`: `name`, `items[]` (`name`, `value`) |
| `defaults.json` | `classes.<Class>.<Property>` raw default values (rbx-dom `reflection-defaults` shape) |
| `default-overrides.json` | defaults corrected by hand; typed by the property's schema type |
| `baseline.toml` | member counts at conversion time; `crates/sentez-reflection/tests/schema.rs` requires the schema to stay at or above them |

## Members

`kind` is `Property`, `Function`, `Event` or `Callback`. Every member has `name`, `tags`,
`security_read`, `security_write`.

* Property: `type {category,name}`, `category` (Properties panel group), `can_save`, `can_load`; read-only is the `ReadOnly` tag; visibility is `security_read` plus the `Hidden` / `NotBrowsable` / `Deprecated` tags.
* Function / Callback: `params[] {name,type,default?}`, `returns[] {category,name}`.
* Event: `params[]`.

Properties panel order and category order are data in `data/config/properties.toml`; class icons are in `data/theme/class_icons.toml`.

## Provenance

The first version was produced once by `tools/convert_api_dump.py` from the legacy dump (the last commit
that contains it is `1e7bdb3`, `data/api/api-dump.json`). The dump, `build.rs` access to it and
`scripts/update-api-dump.sh` were removed. Future changes edit `data/schema/*.json` directly; behaviour is
matched against Roblox Studio (class and property names, order, defaults, error wording).

## Consumers

`sentez-reflection` (`ClassDb::from_schema`), `sentez-types/build.rs` (generates `names::*` constants),
`scripts/audit-data.py`, and the Studio property-row test.

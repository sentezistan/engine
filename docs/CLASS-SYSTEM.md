# Class system

One definition per class, written in Rust, in `crates/sentez-reflection/src/classes/`.
`ClassDb`, the Properties panel, Explorer, the Luau bridge, save files and `sentez_types::names` read only these.

## What others do

| System | How a class is declared | Kept here |
|---|---|---|
| Godot `ClassDB` | `GDCLASS` plus `_bind_methods()`; explicit `register_class` calls at start-up | one explicit registry, names + type + usage + default per property |
| Unreal reflection | `UCLASS` / `UPROPERTY` annotations; Unreal Header Tool generates the tables before compiling | the annotation lives next to the member; metadata is a compile-time table |
| `bevy_reflect` | `#[derive(Reflect)]` on a struct; optional link-time registration through `inventory` | not used: instances here are dynamic property bags, not one struct per class |

## Decision: declarative macro (`class!`, `enumeration!`)

* A derive needs a proc-macro crate (`syn`, `quote`) and one Rust struct per class; neither buys anything for a
  property bag.
* `build.rs` generation needs a second description language, which would again be data beside the code.
* `inventory` / `linkme` add a dependency and hide what is registered; `build.rs` discovers the definition files in sorted path order.
* The macro expands to `static` tables, so nothing is parsed at start-up.

`sentez-types` cannot depend on `sentez-reflection`, so its `build.rs` reads the `class!` and `prop` lines of the
definition files to generate `names::*`. Datatype member names come from `classes/datatypes.rs` the same way.

## Writing a class

Put one macro expression in a snake_case file under its group. The build collects files below `classes/<group>/` automatically. Test each class in its behavior layer. `ExternalClass` preserves a signature for a type outside the registry. Change it to `Class` when implementing that type.

```rust
class!(Part: FormFactorPart [] {
    default BottomSurface = d::item("SurfaceType", 4);   // inherited property, different default here
    prop Shape: Enum PartType in "Part" [NotReplicated] (None None) [load];
    //   name   category type   panel group  tags      (read write security)  [save load] = default
    fn Name(arg: Primitive string = "x") -> Primitive void [] (None);
    event Name(arg: Class BasePart) [] (None);
});
```

Sections appear in this order: `default`, `prop`, `fn`, `event`, `callback`. A property without `=` defaults to the
zero value of its type. Names that are not Rust identifiers are written as strings (`"Pivot Offset"`, `"string?"`).

## Unsupported classes and members

Classes outside the registry cannot be created (`Instance.new` raises an error). A loader keeps the unknown
classes and properties of a file and writes them back on save.

## Measured cost

Release build, Linux, 2 cores; `96a96a0` (JSON schema) against `f1f4221` (code definitions).

| | before | after |
|---|---|---|
| building `ClassDb` (median of 5) | 14.5 ms | 1.15 ms |
| `sentez` binary | 11 289 544 B | 9 693 864 B |
| classes / enums | 955 / 664 | 299 / 271 |

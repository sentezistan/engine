#!/usr/bin/env python3
"""One-time converter: legacy Roblox API dump -> Sentez schema (data/schema/*.json).

After the schema is committed the dump is not needed by any build, test or runtime path.
Usage: python3 tools/convert_api_dump.py <api-dump.json> <reflection-defaults.json> <default-overrides.json> [out_dir]
"""
import json, sys
from pathlib import Path

dump_path, defaults_path, overrides_path = map(Path, sys.argv[1:4])
out = Path(sys.argv[4] if len(sys.argv) > 4 else "data/schema")
dump = json.loads(dump_path.read_text(encoding="utf8"))


def tags(raw):
    return [t for t in raw if isinstance(t, str)]


def vtype(raw):
    return {"category": raw["Category"], "name": raw["Name"]}


def params(raw):
    res = []
    for p in raw:
        item = {"name": p["Name"], "type": vtype(p["Type"])}
        if p.get("Default") is not None:
            item["default"] = p["Default"]
        res.append(item)
    return res


def returns(raw):
    if raw is None:
        return []
    return [vtype(r) for r in (raw if isinstance(raw, list) else [raw])]


def member(m):
    sec = m.get("Security", "None")
    read, write = (sec.get("Read", "None"), sec.get("Write", "None")) if isinstance(sec, dict) else (sec, sec)
    item = {"kind": m["MemberType"], "name": m["Name"], "tags": tags(m.get("Tags", [])),
            "security_read": read, "security_write": write}
    if m["MemberType"] == "Property":
        item["type"] = vtype(m["ValueType"])
        item["category"] = m.get("Category", "Data")
        ser = m.get("Serialization", {})
        item["can_save"] = bool(ser.get("CanSave", False))
        item["can_load"] = bool(ser.get("CanLoad", False))
    else:
        item["params"] = params(m.get("Parameters", []))
        if m["MemberType"] != "Event":
            item["returns"] = returns(m.get("ReturnType"))
    return item


classes = [{"name": c["Name"], "superclass": c.get("Superclass") if c.get("Superclass") != "<<<ROOT>>>" else None,
            "tags": tags(c.get("Tags", [])), "members": [member(m) for m in c["Members"]]}
           for c in dump["Classes"]]
enums = [{"name": e["Name"], "items": [{"name": i["Name"], "value": i["Value"]} for i in e["Items"]]}
         for e in dump["Enums"]]
defaults = {c: v.get("Defaults", {}) for c, v in json.loads(defaults_path.read_text(encoding="utf8"))["Classes"].items()}

props = sum(1 for c in classes for m in c["members"] if m["kind"] == "Property")
funcs = sum(1 for c in classes for m in c["members"] if m["kind"] == "Function")
events = sum(1 for c in classes for m in c["members"] if m["kind"] == "Event")
out.mkdir(parents=True, exist_ok=True)
dumps = lambda v: json.dumps(v, ensure_ascii=False, separators=(",", ":"))
(out / "classes.json").write_text(dumps({"version": dump.get("Version", 1), "classes": classes}), encoding="utf8")
(out / "enums.json").write_text(dumps({"enums": enums}), encoding="utf8")
(out / "defaults.json").write_text(dumps({"classes": defaults}), encoding="utf8")
(out / "default-overrides.json").write_text(overrides_path.read_text(encoding="utf8"), encoding="utf8")
(out / "baseline.toml").write_text(
    "# Counts of the legacy dump at conversion time; tests require the schema to stay >= these.\n"
    f"classes = {len(classes)}\nenums = {len(enums)}\nproperties = {props}\nfunctions = {funcs}\n"
    f"events = {events}\ncallbacks = {sum(1 for c in classes for m in c['members'] if m['kind'] == 'Callback')}\n"
    f"enum_items = {sum(len(e['items']) for e in enums)}\n", encoding="utf8")
print(len(classes), "classes", props, "properties", funcs, "functions", events, "events", len(enums), "enums")

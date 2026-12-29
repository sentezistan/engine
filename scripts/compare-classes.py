"""Compare declarations and index source evidence. Never build or import reference code."""
import collections
import json
import re
import sys
import tomllib
from pathlib import Path

CLASSES = Path("crates/sentez-reflection/src/classes")
KINDS = dict(prop="Property", fn="Function", event="Event", callback="Callback")
HEADER = re.compile(r"class!\(\s*(\w+)(?:\s*:\s*(\w+))?\s*\[([^]]*)\]")
MEMBER = re.compile(r"^\s*(prop|fn|event|callback)\s+(\w+)", re.M)
PROP = re.compile(r'^\s*prop\s+(\w+):\s+(\w+)\s+(\S+)\s+in "([^"]*)"\s+\[([^]]*)\]\s+\((\w+)\s+(\w+)\)\s+\[([^]]*)\]', re.M)
FLAGS = {"Hidden", "NotBrowsable", "ReadOnly", "Deprecated", "NotScriptable", "NotReplicated"}


def local(text):
    match = HEADER.search(text)
    if not match:
        raise ValueError(text[:80])
    name, parent, tags = match.groups()
    members = {KINDS[k] + "." + n for k, n in MEMBER.findall(text)}
    props = {}
    for key, category, ty, group, flags, read, write, storage in PROP.findall(text):
        props[key] = {
            "type": category + " " + ty, "panel": group,
            "flags": sorted(FLAGS.intersection(flags.split())),
            "read": read, "write": write, "save": "save" in storage.split(),
            "load": "load" in storage.split(),
        }
    if len(props) != sum(k.startswith("Property.") for k in members):
        raise ValueError(f"Unparsed properties in {name}: {members - {'Property.' + p for p in props}}")
    return name, parent, tags.split(), members, props


def reference(row):
    members, props = set(), {}
    for m in row["Members"]:
        name = m["Name"]
        members.add(m["MemberType"] + "." + name)
        if m["MemberType"] != "Property":
            continue
        ty = m["ValueType"]
        sec = m.get("Security", {})
        if isinstance(sec, str):
            sec = dict(Read=sec, Write=sec)
        persist = m.get("Serialization", {})
        props[name] = {
            "type": ty["Category"] + " " + ty["Name"], "panel": m.get("Category"),
            "flags": sorted(FLAGS.intersection(t for t in m.get("Tags", []) if isinstance(t, str))),
            "read": sec.get("Read", "None"), "write": sec.get("Write", "None"),
            "save": persist.get("CanSave"), "load": persist.get("CanLoad"),
        }
    return members, props


def evidence(root, names):
    result = collections.defaultdict(dict)
    token = re.compile(r'(?:\b(?:names|n|classes)::|")([A-Z]\w+)(?:"|\b)')
    for folder in ("src", "crates"):
        for path in sorted((root / folder).rglob("*.rs")):
            file = path.relative_to(root).as_posix()
            if any(x in file for x in ("/tests/", "tests.rs", "sentez-reflection", "api_stubs", "sentez-types", "/examples/")):
                continue
            if "render" in file or "/gui/" in file:
                area = "render"
            elif "physics" in file:
                area = "physics"
            elif file.startswith("src/") or "sentez-studio" in file:
                area = "editor"
            else:
                area = "runtime"
            for line_no, line in enumerate(path.read_text(encoding="utf8").splitlines(), 1):
                if line.strip().startswith("//"):
                    continue
                for name in token.findall(line):
                    if name in names:
                        result[name].setdefault(area, f"{file}#L{line_no}")
    return result


def icon_tables(source):
    """Read only default glyph and tint declarations, without executing reference code."""
    colors = dict(re.findall(r"const (\w+): Color32 = Color32::from_rgb\(([\d, ]+)\)", source))

    def rows(block):
        pattern = r'\("(\w+)",\s*"([^"]+)",\s*(?:Color32::from_rgb\(([\d, ]+)\)|(\w+))\)'
        result = []
        for name, glyph, rgb, color in re.findall(pattern, block):
            result.append((name, glyph, list(map(int, (rgb or colors[color]).split(",")))))
        if len(result) != block.count('("'):
            raise ValueError("Unrecognized reference icon expression")
        return result

    direct = rows(source.split("const TABLE:", 1)[1].split("];", 1)[0])
    families = rows(source.split("let family:", 1)[1].split("];", 1)[0])
    tail = source.split("for (base, i, c)", 1)[1].split("pub fn effective_icon_for", 1)[0]
    fallback = []
    pairs = re.findall(r'\("([^"]+)",\s*(\w+)\)', tail)
    for role, (glyph, color) in zip(("service", "fallback"), pairs, strict=True):
        fallback.append((role, glyph, list(map(int, colors[color].split(",")))))
    return direct, families, fallback


def pick_icon(tables, chain, service):
    direct, families, fallback = tables
    for key, icon, color in direct:
        if key == chain[0]:
            return icon, color
    for key, icon, color in families:
        if key in chain:
            return icon, color
    return fallback[0 if service else 1][1:]


def compare_icons(root, classes, remote):
    config = tomllib.loads(Path("data/theme/class_icons.toml").read_text(encoding="utf8"))
    ours = ([(r["class"], r["icon"], r["color"]) for r in config["icon"]],
            [(r["base"], r["icon"], r["color"]) for r in config["family"]],
            [(k, config[k]["icon"], config[k]["color"]) for k in ("service", "fallback")])
    theirs = icon_tables((root / "src/class_icons.rs").read_text(encoding="utf8"))
    for name, row in classes.items():
        chain = [name]
        while classes[chain[-1]]["parent"]:
            parent = classes[chain[-1]]["parent"]
            assert parent not in chain
            chain.append(parent)
        local_icon = pick_icon(ours, chain, row["service"])
        ref_chain = [name]
        while ref_chain[-1] in remote:
            parent = remote[ref_chain[-1]].get("Superclass")
            if not parent or parent == "<<<ROOT>>>":
                break
            assert parent not in ref_chain
            ref_chain.append(parent)
        other_icon = pick_icon(theirs, ref_chain, "Service" in remote.get(name, {}).get("Tags", []))
        row["icons"] = [local_icon, other_icon]
        print("ICON", name, local_icon[0], *local_icon[1], other_icon[0], *other_icon[1])


def compare(root, pin):
    rows = json.loads((root / "api-dump.json").read_text(encoding="utf-8-sig"))["Classes"]
    remote = {row["Name"]: row for row in rows}
    classes = {}
    for file in sorted(CLASSES.glob("**/*/*.rs")):
        name, parent, tags, members, props = local(file.read_text(encoding="utf8"))
        assert name not in classes
        classes[name] = (file, parent, tags, members, props)
    assert "Instance" in classes and "Workspace" in remote
    ours = evidence(Path("."), classes)
    theirs = evidence(root, classes)
    output = {}
    for name, (file, parent, tags, members, props) in sorted(classes.items()):
        ref = remote.get(name)
        other, fields = reference(ref) if ref else (set(), {})
        changed = {}
        for key in sorted(props.keys() & fields.keys()):
            diff = {k: [v, fields[key][k]] for k, v in props[key].items()
                    if fields[key][k] is not None and v != fields[key][k]}
            if diff:
                changed[key] = diff
        metadata = {}
        if ref:
            base = ref.get("Superclass")
            if base == "<<<ROOT>>>":
                base = None
            if parent != base:
                metadata["parent"] = [parent, base]
            for tag in ("Service", "NotCreatable", "NotBrowsable", "Deprecated"):
                if (tag in tags) != (tag in ref.get("Tags", [])):
                    metadata[tag] = [tag in tags, tag in ref.get("Tags", [])]
        output[name] = dict(file=file.as_posix(), service="Service" in tags, parent=parent,
            found=bool(ref), metadata=metadata, properties=changed, common=len(members & other),
            local_only=sorted(members - other), reference_only=sorted(other - members),
            sentez=ours[name], rustudio=theirs[name])
    compare_icons(root, output, remote)
    return dict(pin=pin, classes=output, outside_scope=sorted(remote.keys() - classes.keys()))


def write(report):
    classes = report["classes"]
    lines = ["# Sentez / Rustudio", "", report["pin"], "",
             "Direct declarations only. Source links are leads, not proof of working behavior.",
             "See comparison.json for property differences in [Sentez, Rustudio] order.", "",
             "|Class|Service|Common|Sentez only|Rustudio only|Property changes|Default icon and RGB|Sentez references|Rustudio references|",
             "|---|---|---:|---:|---:|---:|---|---|---|"]
    for name, r in classes.items():
        def links(side):
            base = "https://github.com/" + ("rustudio-org/rustudio/blob/" + report["pin"] if side == "rustudio" else "solidsoldi/lele/blob/" + report["commit"])
            return " ".join(f"[{k}]({base}/{v})" for k, v in r[side].items()) or "-"
        lines.append(f"|{name}|{r['service']}|{r['common']}|{len(r['local_only'])}|{len(r['reference_only']) if r['found'] else 'absent'}|{len(r['properties'])}|{'match' if r['icons'][0] == r['icons'][1] else 'different'}|{links('sentez')}|{links('rustudio')}|")
        print("CLASS", name, int(r["service"]), int(r["found"]), r["common"], len(r["local_only"]), len(r["reference_only"]), len(r["properties"]), len(r["metadata"]))
    print("TOTAL", len(classes), sum(r["service"] for r in classes.values()), len(report["outside_scope"]))
    Path("comparison.json").write_text(json.dumps(report, indent=2), encoding="utf8")
    Path("comparison.md").write_text("\n".join(lines) + "\n", encoding="utf8")


if __name__ == "__main__":
    report = compare(Path(sys.argv[1]), sys.argv[2])
    report["commit"] = sys.argv[3]
    write(report)

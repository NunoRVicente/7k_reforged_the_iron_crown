#!/usr/bin/env python3
"""Generate crates/sk_formats/src/gamefile/records.rs from reference/7kaa/include/OGF_REC.h.

The saved-game records (`*GF` structs, `#pragma pack(1)`) are parsed from the header. Their layout is not
computed here: a probe program is compiled against the real header with the reference build's flags and
prints sizeof/offsetof for every struct and field. The generated Rust uses those numbers, and const
assertions in it check that they agree with the Rust field types.

Needs the reference build configured first (scripts/build-reference.sh). Stdlib only. Run from anywhere:

    python3 scripts/gen-gf-records.py
"""

import os
import re
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REF = os.path.join(ROOT, "reference", "7kaa")
BUILD = os.path.join(ROOT, "reference", "build-native")
HEADER = os.path.join(REF, "include", "OGF_REC.h")
OUT = os.path.join(ROOT, "crates", "sk_formats", "src", "gamefile", "records.rs")

PRIMS = {
    "int8_t": "i8",
    "uint8_t": "u8",
    "int16_t": "i16",
    "uint16_t": "u16",
    "int32_t": "i32",
    "uint32_t": "u32",
    "float": "f32",
}
RUST_KEYWORDS = {
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for", "if", "impl",
    "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "static", "struct",
    "super", "trait", "true", "type", "unsafe", "use", "where", "while", "async", "await", "dyn", "abstract",
    "become", "box", "do", "final", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try",
    "gen",
}
# typedef GameFileDate GameFileDateGF; GameFileDate is defined in OGFILE.h.
EXTRA_STRUCTS = {"GameFileDateGF": [("uint32_t", "dwLowDateTime", 0), ("uint32_t", "dwHighDateTime", 0)]}

FIELD_RE = re.compile(r"^\s*([A-Za-z_0-9]+)\s+([A-Za-z_0-9]+)((?:\[[^\]]+\])*);\s*(//.*)?$")


def parse_header():
    lines = open(HEADER, encoding="latin-1").read().split("\n")
    start = next(i for i, l in enumerate(lines) if l.strip() == "#pragma pack(1)")
    end = next(i for i, l in enumerate(lines) if l.strip() == "#pragma pack()" and i > start)
    structs = []  # (name, [(ctype, field, ndims)])
    cur = None
    for line in lines[start + 1 : end]:
        s = line.strip()
        if not s or s.startswith("//") or s.startswith("typedef") or s == "{":
            continue
        m = re.match(r"^struct ([A-Za-z_0-9]+)$", s)
        if m:
            cur = (m.group(1), [])
            continue
        if s == "};":
            structs.append(cur)
            cur = None
            continue
        m = FIELD_RE.match(line)
        if not m or cur is None:
            sys.exit(f"unparsed line in OGF_REC.h: {line!r}")
        ctype, field, dims = m.group(1), m.group(2), m.group(3)
        cur[1].append((ctype, field, dims.count("[")))
    return structs


def probe(structs):
    """Compile and run a program that prints the real layout of every struct."""
    out = ["#include <cstddef>", "#include <cstdio>", "#include <OGF_REC.h>", "int main() {"]
    for name, fields in structs:
        out.append(f'  printf("S {name} %zu\\n", sizeof({name}));')
        for ctype, field, ndims in fields:
            acc = f"(({name}*)0)->{field}"
            dims = []
            for d in range(ndims):
                dims.append(f"sizeof({acc}{'[0]' * d})/sizeof({acc}{'[0]' * (d + 1)})")
            fmt = " ".join(["%zu"] * len(dims))
            args = "".join(f", (size_t)({x})" for x in dims)
            out.append(
                f'  printf("F {name} {field} %zu %zu {fmt}\\n", offsetof({name}, {field}), sizeof({acc}){args});'
            )
    out.append("  return 0;\n}")
    with tempfile.TemporaryDirectory() as tmp:
        src = os.path.join(tmp, "probe.cpp")
        exe = os.path.join(tmp, "probe")
        open(src, "w").write("\n".join(out) + "\n")
        cflags = []
        try:
            cflags += subprocess.check_output(["sdl2-config", "--cflags"], text=True).split()
        except (OSError, subprocess.CalledProcessError):
            pass
        cmd = [
            os.environ.get("CXX", "c++"),
            "-DHAVE_CONFIG_H",
            "-I" + os.path.join(REF, "src"),
            "-I" + os.path.join(BUILD, "include"),
            "-I" + os.path.join(REF, "include"),
            "-include",
            os.path.join(BUILD, "include", "config.h"),
            "-fsigned-char",
            "-w",
            *cflags,
            src,
            "-o",
            exe,
        ]
        subprocess.check_call(cmd)
        text = subprocess.check_output([exe], text=True)
    sizes, fields = {}, {}
    for line in text.splitlines():
        p = line.split()
        if p[0] == "S":
            sizes[p[1]] = int(p[2])
        else:
            fields[(p[1], p[2])] = (int(p[3]), int(p[4]), [int(x) for x in p[5:]])
    return sizes, fields


def rust_type(ctype, dims):
    t = PRIMS.get(ctype, ctype)
    for n in reversed(dims):
        t = f"[{t}; {n}]"
    return t


def rust_field(name):
    return f"r#{name}" if name in RUST_KEYWORDS else name


def generate(structs, sizes, fields):
    o = [
        "// @generated by scripts/gen-gf-records.py from reference/7kaa/include/OGF_REC.h. Do not edit.",
        "//",
        "// One Rust struct per `#pragma pack(1)` saved-game record. Field names, order and types follow the",
        "// header; offsets and sizes come from the C++ compiler (sizeof/offsetof). The generator checks that",
        "// every struct is packed, and the const assertions check the Rust field types against the C++ sizes.",
        "",
        "#![allow(non_camel_case_types, non_snake_case)]",
        "",
        "use super::record::{Decode, FieldPath, Value, Visit};",
        "",
    ]
    all_structs = [("GameFileDateGF", [(t, f, 0) for t, f, _ in EXTRA_STRUCTS["GameFileDateGF"]])] + structs
    extra_layout = {("GameFileDateGF", "dwLowDateTime"): (0, 4, []), ("GameFileDateGF", "dwHighDateTime"): (4, 4, [])}
    sizes = dict(sizes, GameFileDateGF=8)
    for name, flds in all_structs:
        lay = []
        for ctype, field, _ in flds:
            off, size, dims = fields.get((name, field)) or extra_layout[(name, field)]
            lay.append((ctype, field, off, size, dims))
        o.append(f"/// `{name}` ({sizes[name]} bytes).")
        o.append("#[derive(Debug, Clone, PartialEq)]")
        o.append(f"pub struct {name} {{")
        for ctype, field, off, size, dims in lay:
            o.append(f"    pub {rust_field(field)}: {rust_type(ctype, dims)},")
        o.append("}")
        o.append("")
        o.append(f"impl Decode for {name} {{")
        o.append(f"    const SIZE: usize = {sizes[name]};")
        o.append("    fn decode(b: &[u8]) -> Self {")
        o.append("        Self {")
        for ctype, field, off, size, dims in lay:
            o.append(f"            {rust_field(field)}: Decode::decode(&b[{off}..]),")
        o.append("        }")
        o.append("    }")
        o.append("}")
        o.append("")
        o.append(f"impl Visit for {name} {{")
        o.append("    fn visit(&self, p: &mut FieldPath, f: &mut dyn FnMut(&FieldPath, Value)) {")
        for ctype, field, off, size, dims in lay:
            o.append(f'        p.field("{field}", &self.{rust_field(field)}, f);')
        o.append("    }")
        o.append("}")
        o.append("")
        # The C++ layout must be packed: each field ends where the next starts, the last at sizeof.
        for i, (ctype, field, off, size, dims) in enumerate(lay):
            nxt = lay[i + 1][2] if i + 1 < len(lay) else sizes[name]
            if off + size != nxt:
                sys.exit(f"{name}.{field}: offset {off} + size {size} != {nxt} (padding?)")
        # The Rust field types must have the C++ field sizes.
        o.append("const _: () = {")
        for ctype, field, off, size, dims in lay:
            o.append(f"    assert!(<{rust_type(ctype, dims)} as Decode>::SIZE == {size});")
        o.append("};")
        o.append("")
    return "\n".join(o)


def main():
    structs = parse_header()
    sizes, fields = probe(structs)
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    open(OUT, "w").write(generate(structs, sizes, fields))
    # Format with the workspace's rustfmt.toml, so a regenerated file matches the committed one.
    subprocess.check_call(["rustfmt", "--edition", "2024", OUT])
    print(f"wrote {os.path.relpath(OUT, ROOT)}: {len(structs) + 1} structs")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Generate crates/sk_data/src/db_records.rs from the `*Rec` structs in reference/7kaa/include.

The game reads each DBF record by casting it to a `*Rec` struct of `char` fields and reading them by offset,
with the lengths named in the struct's own enum (`UnitRec::UNIT_PARA_LEN`). The generated Rust gives each
struct a module with its size, its enum constants and one `F { off, len }` per field, all measured by the
C++ compiler (sizeof/offsetof), so the Rust loaders read the same bytes as the C++ ones.

Needs the reference build configured first (scripts/build-reference.sh). Stdlib only:

    python3 scripts/gen-db-records.py
"""

import os
import re
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REF = os.path.join(ROOT, "reference", "7kaa")
BUILD = os.path.join(ROOT, "reference", "build-native")
OUT = os.path.join(ROOT, "crates", "sk_data", "src", "db_records.rs")

RUST_KEYWORDS = {"type", "loop", "match", "move", "ref", "use", "where", "fn", "mod", "impl", "trait", "self", "box"}

# Header, then the record structs it declares that the game data loaders use.
HEADERS = {
    "OFIRMRES.h": ["FirmRec", "FirmBuildRec", "FirmFrameRec", "FirmBitmapRec"],
    "OGODRES.h": ["GodRec"],
    "OHILLRES.h": ["HillBlockRec"],
    "OMONSRES.h": ["MonsterRec"],
    "OPLANT.h": ["PlantRec", "PlantBitmapRec"],
    "ORACERES.h": ["RaceRec", "RaceNameRec"],
    "ORAWRES.h": ["RawRec"],
    "OROCKRES.h": ["RockRec", "RockBlockRec", "RockBitmapRec", "RockAnimRec"],
    "OSERES.h": ["SERec"],
    "OSNOWRES.h": ["SnowRec"],
    "OSPRTRES.h": ["SpriteRec", "SpriteActionRec", "SubSpriteRec"],
    "OSFRMRES.h": ["SpriteFrameRec"],
    "OTECHRES.h": ["TechClassRec", "TechRec"],
    "OTERRAIN.h": ["TerrainRec", "TerrainSubRec", "TerrainAnimRec"],
    "OTOWNREC.h": ["TownLayoutRec", "TownSlotRec", "TownBuildTypeRec", "TownBuildRec", "TownNameRec"],
    "OUNITRES.h": ["UnitRec", "UnitAttackRec"],
    "OWALLRES.h": ["WallRec"],
}


def snake(name):
    return re.sub(r"(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])", "_", name).lower()


def parse():
    structs = []  # (header, name, [enum consts], [(field, is_array)])
    for header, names in HEADERS.items():
        text = open(os.path.join(REF, "include", header), encoding="latin-1").read()
        text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
        text = re.sub(r"//[^\n]*", "", text)
        for name in names:
            m = re.search(r"^struct " + name + r"\s*\{(.*?)^\};", text, flags=re.S | re.M)
            if not m:
                sys.exit(f"{header}: struct {name} not found")
            body = m.group(1)
            consts = []
            for e in re.findall(r"enum\s*\{(.*?)\}", body, flags=re.S):
                consts += [c.split("=")[0].strip() for c in e.split(",") if c.strip()]
            body = re.sub(r"enum\s*\{.*?\}\s*;", "", body, flags=re.S)
            fields = []
            for decl in [d.strip() for d in body.split(";") if d.strip()]:
                fm = re.fullmatch(r"char\s+(\w+)\s*(\[[^\]]+\])?", decl)
                if not fm:
                    sys.exit(f"{header} {name}: unexpected member {decl!r}")
                fields.append(fm.group(1))
            structs.append((header, name, consts, fields))
    return structs


def probe(structs):
    src = ["#include <cstddef>", "#include <cstdio>"]
    src += [f"#include <{h}>" for h in HEADERS]
    src.append("int main() {")
    for _, name, consts, fields in structs:
        src.append(f'  printf("S {name} %zu\\n", sizeof({name}));')
        for c in consts:
            src.append(f'  printf("E {name} {c} %d\\n", (int){name}::{c});')
        for f in fields:
            src.append(
                f'  printf("F {name} {f} %zu %zu\\n", offsetof({name}, {f}), sizeof((({name}*)0)->{f}));'
            )
    src.append("  return 0;\n}")
    with tempfile.TemporaryDirectory() as tmp:
        path = os.path.join(tmp, "probe.cpp")
        exe = os.path.join(tmp, "probe")
        open(path, "w").write("\n".join(src) + "\n")
        cflags = []
        try:
            cflags += subprocess.check_output(["sdl2-config", "--cflags"], text=True).split()
        except (OSError, subprocess.CalledProcessError):
            pass
        subprocess.check_call(
            [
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
                path,
                "-o",
                exe,
            ]
        )
        text = subprocess.check_output([exe], text=True)
    sizes, consts, fields = {}, {}, {}
    for line in text.splitlines():
        p = line.split()
        if p[0] == "S":
            sizes[p[1]] = int(p[2])
        elif p[0] == "E":
            consts[(p[1], p[2])] = int(p[3])
        else:
            fields[(p[1], p[2])] = (int(p[3]), int(p[4]))
    return sizes, consts, fields


def generate(structs, sizes, consts, fields):
    o = [
        "// @generated by scripts/gen-db-records.py from the `*Rec` structs in reference/7kaa/include. Do not edit.",
        "//",
        "// One module per DBF record struct: its size, its enum constants and each field's offset and length,",
        "// as measured by the C++ compiler. Loaders read fields at these offsets, as the game does.",
        "",
        "#![allow(non_upper_case_globals, dead_code)]",
        "",
        "use crate::rec::{F, RecDef};",
        "",
    ]
    for header, name, cs, fs in structs:
        o.append(f"/// `struct {name}` (`{header}`), {sizes[name]} bytes.")
        o.append(f"pub mod {snake(name)} {{")
        o.append("    use super::{F, RecDef};")
        o.append(f'    pub const REC: RecDef = RecDef {{ name: "{name}", size: {sizes[name]} }};')
        for c in cs:
            o.append(f"    pub const {c}: usize = {consts[(name, c)]};")
        end = 0
        for f in fs:
            off, size = fields[(name, f)]
            if off != end:
                sys.exit(f"{name}.{f}: offset {off}, expected {end} (padding?)")
            end = off + size
            ident = f"r#{f}" if f in RUST_KEYWORDS else f
            o.append(f"    pub const {ident}: F = F {{ off: {off}, len: {size} }};")
        idents = ", ".join(f'("{f}", {"r#" + f if f in RUST_KEYWORDS else f})' for f in fs)
        o.append(f"    /// Every field, in struct order.")
        o.append(f"    pub const FIELDS: &[(&str, F)] = &[{idents}];")
        if end != sizes[name]:
            sys.exit(f"{name}: fields end at {end}, sizeof is {sizes[name]}")
        o.append("}")
        o.append("")
    return "\n".join(o)


def main():
    structs = parse()
    sizes, consts, fields = probe(structs)
    open(OUT, "w").write(generate(structs, sizes, consts, fields))
    subprocess.check_call(["rustfmt", "--edition", "2024", OUT])
    print(f"wrote {os.path.relpath(OUT, ROOT)}: {len(structs)} record structs")


if __name__ == "__main__":
    main()

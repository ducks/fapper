"""Check this application's F7 loader contract using GNU readelf."""

import csv
import hashlib
import json
import os
import struct
import subprocess
import sys
from pathlib import Path

file = Path(sys.argv[1])
blob = file.read_bytes()
general = sys.argv[3:] == ["--json"]


def require(condition, message):
    if not condition:
        raise SystemExit(f"Invalid FAP: {message}")


def readelf(*options):
    return subprocess.check_output(
        ["readelf", "-W", *options, file], text=True, env=dict(os.environ, LC_ALL="C")
    ).splitlines()


require(len(blob) >= 52 and blob[:6] == b"\x7fELF\x01\x01", "need little-endian ELF32")
kind, arch, version, entry = struct.unpack_from("<HHII", blob, 16)
require((kind, arch, version) == (1, 40, 1), "need relocatable ARM")
require(
    struct.unpack_from("<I", blob, 36)[0] & 0x400
    or (general and any("Tag_ABI_VFP_args: VFP registers" in l for l in readelf("-A"))),
    "need hard float",
)
sections = {}
for line in readelf("-S"):
    fields = line.partition("]")[2].split()
    if fields and fields[0].startswith("."):
        sections[fields[0]] = tuple(int(i, 16) for i in fields[3:5])
require({".text", ".fapmeta", ".rel.text", ".symtab"} <= sections.keys(), "sections")
offset, size = sections[".fapmeta"]
with open(sys.argv[2], newline="") as sdk:
    version_string = next(
        row[2] for row in csv.reader(sdk) if row[:2] == ["Version", "+"]
    )
require(version_string in ("88.2", "73.0"), "unknown SDK")
major, minor = map(int, version_string.split("."))
manifest = struct.unpack_from("<IIIHHI32s", blob, offset)
require(
    size == 85 and manifest[:4] == (0x52474448, 1, major << 16 | minor, 7),
    "manifest or API mismatch",
)
name = manifest[6].rstrip(b"\0").decode()
require(1024 <= manifest[4] <= 8192 and name.isprintable() and name, "manifest bounds")
require(
    general or (manifest[4:6] == (4096, 1) and name == "Fapper"), "unexpected manifest"
)
symbols = [line.split() for line in readelf("-s") if len(line.split()) == 8]
require(
    entry & 1
    and entry < sections[".text"][1]
    and any(
        (
            s[-1] == "_start"
            or (general and s[3] == "FUNC" and s[4] == "GLOBAL" and s[6] != "UND")
        )
        and int(s[1], 16) == entry
        for s in symbols
    ),
    "Thumb entry",
)
imports = {s[-1] for s in symbols if s[-2] == "UND"}
with open(sys.argv[2], newline="") as sdk:
    exports = {
        row[2]
        for row in csv.reader(sdk)
        if row[0] in ("Function", "Variable") and row[1] == "+"
    }
require(imports and imports <= exports, f"SDK imports {sorted(imports - exports)}")
relocs = [line.split()[2] for line in readelf("-r") if "R_ARM_" in line]
supported = {
    "R_ARM_" + suffix
    for suffix in (
        "ABS32",
        "REL32",
        "THM_CALL",
        "THM_JUMP24",
        "THM_MOVW_ABS_NC",
        "THM_MOVT_ABS",
    )
}
require(relocs and set(relocs) <= supported, "unsupported relocation")
if general:
    require(
        hashlib.sha256(Path(sys.argv[2]).read_bytes()).hexdigest()
        == {
            "88.2": "5c9505984a19be218c19400d43ab9c7056996d003e69809945d9db03e95c04bb",
            "73.0": "8bfba80c32b8041913b04c4ca908a49d5fc2f11a8c885ccfd853209e0931abb7",
        }[version_string],
        "unrecognized SDK digest",
    )
    print(
        json.dumps(
            dict(
                schema=1,
                name=name,
                target="F7",
                api=version_string,
                sdk_sha256=hashlib.sha256(Path(sys.argv[2]).read_bytes()).hexdigest(),
                sdk_revision={
                    "88.2": "9e810dc399e027e48ce07751df72168abbb19065",
                    "73.0": "fe424061",
                }[version_string],
                stack=manifest[4],
                version=manifest[5],
                imports=sorted(imports),
                size=len(blob),
                sha256=hashlib.sha256(blob).hexdigest(),
                relocations=len(relocs),
            )
        )
    )
    sys.exit()
print(
    f"F7 API {version_string}, {len(imports)} imports, {len(relocs)} relocations, stack request 4096"
)
print(f"{len(blob)} bytes, sha256 {hashlib.sha256(blob).hexdigest()}")
subprocess.run(["size", "-A", file], check=True)

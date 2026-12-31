"""Check this application's F7 loader contract using GNU readelf."""
import csv
import hashlib
import os
from pathlib import Path
import subprocess
import struct
import sys

file = Path(sys.argv[1])
blob = file.read_bytes()


def require(condition, message):
    if not condition:
        raise SystemExit(f"Invalid FAP: {message}")


def readelf(*options):
    return subprocess.check_output(
        ["readelf", "-W", *options, file], text=True, env=dict(os.environ, LC_ALL="C")
    ).splitlines()


require(blob[:6] == b"\x7fELF\x01\x01", "need little-endian ELF32")
kind, arch, version, entry = struct.unpack_from("<HHII", blob, 16)
require((kind, arch, version) == (1, 40, 1), "need relocatable ARM")
require(struct.unpack_from("<I", blob, 36)[0] & 0x400, "need hard float")
sections = {}
for line in readelf("-S"):
    fields = line.partition("]")[2].split()
    if fields and fields[0].startswith("."):
        sections[fields[0]] = tuple(int(i, 16) for i in fields[3:5])
require({".text", ".fapmeta", ".rel.text", ".symtab"} <= sections.keys(), "sections")
offset, size = sections[".fapmeta"]
with open(sys.argv[2], newline="") as sdk:
    version_string = next(row[2] for row in csv.reader(sdk) if row[:2] == ["Version", "+"])
require(version_string in ("88.2", "73.0"), "unknown SDK")
major, minor = map(int, version_string.split("."))
manifest = struct.unpack_from("<IIIHHI32s", blob, offset)
require(size == 85 and manifest[:6] == (0x52474448, 1, major << 16 | minor, 7, 4096, 1)
        and manifest[6].rstrip(b"\0") == b"Fapper", "unexpected manifest")
symbols = [line.split() for line in readelf("-s") if len(line.split()) == 8]
require(entry & 1 and entry < sections[".text"][1] and
        any(s[-1] == "_start" and int(s[1], 16) == entry for s in symbols), "Thumb entry")
imports = {s[-1] for s in symbols if s[-2] == "UND"}
with open(sys.argv[2], newline="") as sdk:
    exports = {row[2] for row in csv.reader(sdk)
               if row[0] in ("Function", "Variable") and row[1] == "+"}
require(imports and imports <= exports, f"SDK imports {sorted(imports - exports)}")
relocs = [line.split()[2] for line in readelf("-r") if "R_ARM_" in line]
supported = {"R_ARM_" + suffix for suffix in
             ("ABS32", "REL32", "THM_CALL", "THM_JUMP24", "THM_MOVW_ABS_NC", "THM_MOVT_ABS")}
require(relocs and set(relocs) <= supported, "unsupported relocation")
print(f"F7 API {version_string}, {len(imports)} imports, {len(relocs)} relocations, stack request 4096")
print(f"{len(blob)} bytes, sha256 {hashlib.sha256(blob).hexdigest()}")
subprocess.run(["size", "-A", file], check=True)

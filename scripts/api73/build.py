"""Build the existing device source against the official 1.0.1 SDK."""
from pathlib import Path
import hashlib
import json
import shutil
import subprocess
import sys

out = Path("target/api73")
out.mkdir(parents=True, exist_ok=True)
sdk = Path("target/api73.csv")
if not sdk.exists():
    subprocess.run(["curl", "-fsSL", "--retry", "2",
                    "https://raw.githubusercontent.com/flipperdevices/flipperzero-firmware/fe424061c968c41131448697ea587533402dccae/targets/f7/api_symbols.csv",
                    "-o", sdk], check=True)
if hashlib.sha256(sdk.read_bytes()).hexdigest() != "8bfba80c32b8041913b04c4ca908a49d5fc2f11a8c885ccfd853209e0931abb7":
    sys.exit("Firmware 1.0.1 SDK checksum mismatch")
for filename in ["Cargo.toml", "Cargo.lock"]:
    shutil.copyfile(Path(__file__).with_name(filename), out / filename)
shutil.copytree("src", out / "src", dirs_exist_ok=True, ignore=shutil.ignore_patterns("bin"))
source = Path("src/bin/device.rs").read_text()
# 0.12 uses prefixed C enums, a raw record name and the Furi base.h constants.
for prefix in ["InputKey", "InputType", "GuiLayer", "FuriLogLevel"]:
    source = source.replace("sys::" + prefix, "sys::" + prefix + "_" + prefix)
source = source.replace('UnsafeRecord::open(c"gui")', 'UnsafeRecord::open(c"gui".as_ptr())')
source = source.replace("sys::FuriFlagWaitAny.0", "0").replace("sys::FuriWaitForever.0", "u32::MAX")
(out / "src/main.rs").write_text(source)
# The upstream crash macro hard-codes signed char on unsigned-char ARM.
metadata = json.loads(subprocess.check_output(["cargo","metadata","--format-version","1",
    "--locked","--manifest-path", out / "Cargo.toml"]))
bindings = next(p for p in metadata["packages"] if p["name"] == "flipperzero-sys")
local = out / "sys"
shutil.copytree(Path(bindings["manifest_path"]).parent, local, dirs_exist_ok=True)
lib = local / "src/lib.rs"
lib.write_text(lib.read_text().replace("*const ::core::primitive::i8", "*const ::core::ffi::c_char"))
with (out / "Cargo.toml").open("a") as manifest:
    manifest.write('\n[patch.crates-io]\nflipperzero-sys = { path = "sys" }\n')
subprocess.run(["cargo","update","--offline","-p","flipperzero-sys","--manifest-path",out / "Cargo.toml"],check=True)
for variant in ["counter", "navigation", "metrics"]:
    subprocess.run(["cargo", "build", "--manifest-path", out / "Cargo.toml", "--locked",
                    "--release", "--target", "thumbv7em-none-eabihf"] +
                   ([] if variant == "counter" else ["--features", variant]), check=True)
    image = out / "target/thumbv7em-none-eabihf/release/fapper"
    subprocess.run([sys.executable, "scripts/check_fap.py", image, sdk], check=True)
    shutil.copyfile(image, out / (variant + ".fap"))

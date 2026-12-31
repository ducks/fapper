"""Build the official 1.5.1 example from reviewed source and SDK headers."""

import json
import shlex
import struct
import subprocess as sp
import sys
from pathlib import Path

sdk = Path(sys.argv[1]) / "sdk_headers"
source = (
    Path(sys.argv[2])
    / "applications/examples/example_view_holder/example_view_holder.c"
)
opts = json.loads((sdk / "sdk.opts").read_text())
flags = shlex.split(opts["cc_args"].replace("SDK_ROOT_DIR", str(sdk)))
sp.run(
    ["arm-none-eabi-gcc", *flags, "-std=gnu17", "-c", source, "-o", "target/view.o"],
    check=True,
)
sp.run(
    [
        "arm-none-eabi-ld",
        "-r",
        "-T",
        sdk / "f7_sdk/targets/f7/application_ext.ld",
        "-e",
        "example_view_holder_app",
        "target/view.o",
        "-o",
        "target/view.elf",
    ],
    check=True,
)
Path("target/view.meta").write_bytes(
    struct.pack(
        "<IIIHHI32s33x", 0x52474448, 1, 88 << 16 | 2, 7, 4096, 1, b"Example: ViewHolder"
    )
)
sp.run(
    [
        "arm-none-eabi-objcopy",
        "--strip-debug",
        "--add-section",
        ".fapmeta=target/view.meta",
        "target/view.elf",
        "target/view.fap",
    ],
    check=True,
)

"""Exercise rejection paths against copies of our own linked product."""
from pathlib import Path
import subprocess
import sys
import tempfile

artifact = Path("target/fapper.fap").read_bytes()
cases = [
    (b"HDGR", b"BAD!", "manifest"),
    (b"gui_add_view_port", b"gui_bad_view_port", "SDK imports"),
]
with tempfile.TemporaryDirectory() as directory:
    path = Path(directory) / "bad.fap"
    for old, new, expected in cases:
        if artifact.count(old) != 1 or len(old) != len(new):
            raise SystemExit(f"Update the inspection fixture for {old!r}")
        path.write_bytes(artifact.replace(old, new))
        result = subprocess.run(
            [sys.executable, "scripts/check_fap.py", path, "target/api_symbols.csv"],
            capture_output=True, text=True
        )
        if result.returncode != 1 or expected not in result.stderr:
            raise SystemExit(f"Expected rejection for {expected}: {result.stderr}")
        print(f"Correctly rejected invalid {expected}")

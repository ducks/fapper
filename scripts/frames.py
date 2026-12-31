"""Canonical XBM byte order in memory. PBM on disk. No palette in assertions."""

import base64
import html
import json
import struct
import zlib
from hashlib import sha256

HEADER = b"P4\n128 64\n"
REVERSE = bytes(int(f"{i:08b}"[::-1], 2) for i in range(256))


def read(path):
    data = path.read_bytes()
    if not data.startswith(HEADER) or len(data) != len(HEADER) + 1024:
        raise ValueError(f"{path}: expected canonical P4 128x64")
    return data[len(HEADER) :].translate(REVERSE)


def write(path, frame):
    if len(frame) != 1024:
        raise ValueError("expected 1024 bytes")
    path.write_bytes(HEADER + frame.translate(REVERSE))


def png(frame):
    def chunk(name, data):
        return (
            struct.pack(">I", len(data))
            + name
            + data
            + struct.pack(">I", zlib.crc32(name + data))
        )

    rows = b"".join(
        b"\0" + frame[i : i + 16].translate(REVERSE) for i in range(0, 1024, 16)
    )
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", 128, 64, 1, 3, 0, 0, 0))
        + chunk(b"PLTE", bytes.fromhex("fbf1c7282828"))
        + chunk(b"IDAT", zlib.compress(rows))
        + chunk(b"IEND", b"")
    )


def compare(directory, expected, actual):
    diff = bytes(x ^ y for x, y in zip(expected, actual, strict=True))
    points = [[i % 128, i // 128] for i in range(8192) if diff[i // 8] & (1 << (i % 8))]
    box = None
    if points:
        x, y = zip(*points)
        box = [min(x), min(y), max(x), max(y)]
    record = dict(changed=len(points), bbox=box, coordinates=points)
    directory.mkdir()
    for name, data in (
        ("expected", expected),
        ("actual", actual),
        ("difference", diff),
    ):
        write(directory / (name + ".pbm"), data)
        (directory / (name + ".png")).write_bytes(png(data))
        record[name] = sha256(data).hexdigest()
    (directory / "comparison.json").write_text(json.dumps(record))
    del record["coordinates"]
    return record


def report(root, record):
    data = json.dumps(record, indent=2)
    (root / "run.json").write_text(data)
    page = """<!doctype html><meta charset=utf-8><title>Fapper / test evidence</title>
    <style>body{background:#282828;color:#fbf1c7;font:16px monospace;margin:4vw}
    img{width:28vw;image-rendering:pixelated}figure{display:inline-block;margin:0 1vw 1em 0}
    pre{white-space:pre-wrap;overflow-wrap:anywhere}h2{color:#fabd2f}</style>"""
    page += "<h1>Fapper / " + html.escape(record["status"]) + "</h1>"
    for step in record["steps"]:
        if "comparison" in step:
            page += (
                "<h2>"
                + html.escape(step["step"])
                + " · "
                + str(step["comparison"]["changed"])
                + " pixels changed</h2>"
            )
            for name in ("expected", "actual", "difference"):
                image = base64.b64encode(
                    (root / str(step["index"]) / (name + ".png")).read_bytes()
                ).decode()
                page += f'<figure><img alt="{name}" src="data:image/png;base64,{image}"><figcaption>{name}</figcaption></figure>'
    (root / "index.html").write_text(page + "<pre>" + html.escape(data) + "</pre>")

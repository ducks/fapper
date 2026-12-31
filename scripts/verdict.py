"""A failure at a different assertion does not prove mutation detection."""

STEPS = {
    "double": "screen one",
    "stuck": "screen one",
    "shift": "screen zero",
    "glyph": "screen zero",
    "selection": "screen menu",
    "back": "exited",
    "early": "screen one",
    "initial": "screen zero",
    "missing": "screen one",
    "truncated": "send 1I",
}


def detected(name, expected, record):
    if expected == "pass":
        return record["status"] == "pass" and record["cleanup"] == "idle"
    steps = record["steps"]
    return (
        bool(steps)
        and steps[-1]["step"] == STEPS[name]
        and steps[-1]["status"] == "fail"
        and record["status"] == "fail"
        and expected in record.get("error", "")
    )

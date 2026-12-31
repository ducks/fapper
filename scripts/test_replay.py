import json
import tempfile
import unittest
from pathlib import Path

import frames
import replay
from verdict import detected


class ReplayTests(unittest.TestCase):
    def test_comparison(self):
        a = bytes(1024)
        b = b"\x01" + bytes(1022) + b"\x80"
        with tempfile.TemporaryDirectory() as temp:
            d = Path(temp) / "diff"
            result = frames.compare(d, a, b)
            self.assertEqual(result["bbox"], [0, 0, 127, 63])
            self.assertEqual(result["changed"], 2)
            self.assertEqual(frames.read(d / "actual.pbm"), b)
            self.assertEqual(
                json.loads((d / "comparison.json").read_text())["coordinates"],
                [[0, 0], [127, 63]],
            )

    def test_examples(self):
        for path in [
            *Path("fixtures").glob("*/*.json"),
            *Path("examples/gpd-01").glob("*.json"),
        ]:
            if path.name != "corpus.json":
                replay.fixture(path)

    def test_lease(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "mock.lease"
            with replay.lease(path):
                with self.assertRaises(BlockingIOError):
                    replay.lease(path)
            replay.lease(path).close()

    def test_wrong_assertion(self):
        failure = dict(
            status="fail",
            error="frame mismatch",
            steps=[dict(step="screen zero", status="fail")],
        )
        self.assertFalse(detected("double", "frame mismatch", failure))
        self.assertTrue(detected("initial", "frame mismatch", failure))

    def test_invalid(self):
        with tempfile.TemporaryDirectory(dir="target") as temp:
            f = Path(temp) / "invalid.json"
            good = json.loads(Path("fixtures/regressions/counter.json").read_bytes())
            for bad in [
                dict(version=2),
                dict(artifact="/target/file.fap"),
                dict(timeout_ms=-1),
                dict(requires=[]),
                dict(steps=["launch", "screen ../private", "exited"]),
                dict(steps=["launch", "exec", "exited"]),
            ]:
                f.write_text(json.dumps(good | bad))
                with self.assertRaises(ValueError):
                    replay.fixture(f)
            for data in [b'{"version":1,"version":2}', b" " * 16385]:
                f.write_bytes(data)
                with self.assertRaises(ValueError):
                    replay.fixture(f)


if __name__ == "__main__":
    unittest.main()

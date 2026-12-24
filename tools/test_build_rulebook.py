"""Exercise the actual builder's preflight and ownership checks with private fixtures."""
import json
from pathlib import Path
import shutil
import tempfile
import unittest

import build_rulebook as builder


class BuilderTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        shutil.copytree(builder.ROOT / "rules", self.root / "rules")
        (self.root / ".local").mkdir()
        self.sentinel = self.root / ".local" / "sentinel"
        self.sentinel.write_bytes(b"preserve")

    def tearDown(self):
        self.assertEqual(self.sentinel.read_bytes(), b"preserve")

    def test_real_metadata(self):
        data = builder.load_inputs(self.root)
        self.assertEqual(len(data["crops"]["crops"]), 63)

    def test_invalid_crop(self):
        path = self.root / "rules/data/crops.json"
        data = json.loads(path.read_text())
        data["crops"][0]["bounds"] = [0.7, 0.1, 0.2, 0.3]
        path.write_text(json.dumps(data))
        with self.assertRaisesRegex(ValueError, "bounds"):
            builder.build("missing.pdf", root=self.root)
        self.assertFalse((self.root / ".local/rulebook").exists())

    def test_missing_crop_and_duplicate_key(self):
        path = self.root / "rules/data/crops.json"
        original = path.read_text()
        data = json.loads(original)
        data["crops"].pop()
        path.write_text(json.dumps(data))
        with self.assertRaisesRegex(ValueError, "missing required"):
            builder.load_inputs(self.root)
        path.write_text(original.replace('"schema_version": 1', '"schema_version": 1, "schema_version": 1', 1))
        with self.assertRaisesRegex(ValueError, "duplicate"):
            builder.load_inputs(self.root)

    def test_missing_and_wrong_pdf(self):
        wrong = self.root / "wrong.pdf"
        wrong.write_bytes(b"not a PDF")
        for pdf in (self.root / "missing.pdf", wrong):
            with self.assertRaises((OSError, ValueError)):
                builder.build(pdf, root=self.root)
        self.assertEqual(wrong.read_bytes(), b"not a PDF")
        self.assertFalse((self.root / ".local/rulebook").exists())

    def test_existing_output_is_untouched(self):
        dest = self.root / ".local/rulebook"
        dest.mkdir()
        marker = dest / "marker"
        marker.write_bytes(b"existing")
        with self.assertRaisesRegex(ValueError, "already exists"):
            builder.build("missing.pdf", root=self.root)
        self.assertEqual(marker.read_bytes(), b"existing")

    def test_outside_and_symlink_outputs(self):
        for output in ("../escape", ".local/../escape", ".local/nested/name"):
            with self.assertRaisesRegex(ValueError, "direct child"):
                builder.build("missing.pdf", output, self.root)
        target = self.root / ".local/rulebook"
        target.symlink_to(self.root / "missing")
        with self.assertRaisesRegex(ValueError, "already exists"):
            builder.build("missing.pdf", root=self.root)
        self.assertTrue(target.is_symlink())

    def test_extraction_fence_cannot_close_early(self):
        self.assertTrue(builder.fenced("x ```` [bad](x)").startswith("`````text\n"))


if __name__ == "__main__":
    unittest.main()

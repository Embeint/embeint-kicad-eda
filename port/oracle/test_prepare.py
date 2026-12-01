#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Reference exports must bind stored Git bytes, independently of host settings."""

import hashlib
from pathlib import Path
import subprocess
import tarfile
import tempfile
import unittest

from prepare import export_reference


class ReferenceExport(unittest.TestCase):
    def fixture(self, root, attributes=b""):
        subprocess.run(["git", "init", "--quiet", str(root)], check=True)
        for name, data in {"text.h": b"first\nsecond\n", "bytes.bin": b"\0\r\n\xff\n",
                           "subst.h": b"$Format:%H$\n", ".gitattributes": attributes}.items():
            (root / name).write_bytes(data)
        def git(*args):
            return subprocess.check_output(["git", "-c", "core.autocrlf=false",
                                            "-c", "core.eol=lf", *args], cwd=root)
        git("add", ".")
        git("-c", "user.name=Oracle export test", "-c", "user.email=oracle@example.invalid",
            "-c", "commit.gpgsign=false", "commit", "--quiet", "-m", "fixture")
        git("config", "core.autocrlf", "true")
        git("config", "core.eol", "crlf")

    def test_host_crlf_settings_cannot_change_text_or_binary_bytes(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.fixture(root)
            archive = root / "reference.tar"
            hashes = export_reference(root, "HEAD", ["text.h", "bytes.bin"], archive)
            with tarfile.open(archive) as source:
                for name in ("text.h", "bytes.bin"):
                    raw = subprocess.check_output(["git", "cat-file", "blob", "HEAD:" + name], cwd=root)
                    self.assertEqual(source.extractfile(name).read(), raw)
                    self.assertEqual(hashes[name], hashlib.sha256(raw).hexdigest())

    def test_archive_substitution_is_rejected_instead_of_certified(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.fixture(root, b"subst.h export-subst\n")
            with self.assertRaisesRegex(ValueError, "differs from raw pinned blob: subst.h"):
                export_reference(root, "HEAD", ["subst.h"], root / "reference.tar")


if __name__ == "__main__":
    unittest.main()

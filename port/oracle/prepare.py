#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Export the exact reference from Git; works in Windows worktrees and Linux CI."""

import argparse
import hashlib
import io
import json
from pathlib import Path
import subprocess
import tarfile

from pin import KICAD_PIN, SOURCE_PATHS


def export_reference(root, revision, paths, archive):
    # Native Git otherwise applies the workstation's core.eol to text exports.
    subprocess.run(["git", "-c", "core.autocrlf=false", "-c", "core.eol=lf",
                    "archive", "--format=tar", "--output=" + str(archive),
                    revision, *paths], cwd=root, check=True)
    files = {}
    with tarfile.open(archive) as source:
        entries = [entry for entry in source if entry.isfile()]
        requests = b"".join((revision + ":" + entry.name + "\n").encode("utf-8")
                            for entry in entries)
        # cat-file reads stored blobs without checkout filters. Verify every file,
        # including binary inputs and any files affected by archive attributes.
        blobs = io.BytesIO(subprocess.check_output(
            ["git", "cat-file", "--batch"], input=requests, cwd=root))
        for entry in source.getmembers():
            if not entry.isfile():
                if not entry.isdir():
                    raise ValueError("Unexpected non-file in reference: " + entry.name)
                continue
            header = blobs.readline().split()
            if len(header) != 3 or header[1] != b"blob":
                raise ValueError("Missing pinned blob: " + entry.name)
            raw = blobs.read(int(header[2]))
            if blobs.read(1) != b"\n":
                raise ValueError("Invalid pinned blob response: " + entry.name)
            with source.extractfile(entry) as stream:
                exported = stream.read()
            if exported != raw:
                raise ValueError("Reference export differs from raw pinned blob: " + entry.name)
            files[entry.name] = hashlib.sha256(raw).hexdigest()
        if blobs.read():
            raise ValueError("Unexpected extra pinned blob responses")
    return files


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output-dir", required=True, type=Path)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2]
    args.output_dir.mkdir(parents=True, exist_ok=True)
    archive = args.output_dir.resolve() / "reference.tar"
    subprocess.run(["git", "cat-file", "-e", KICAD_PIN + "^{commit}"], cwd=root, check=True)
    files = export_reference(root, KICAD_PIN, SOURCE_PATHS, archive)
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=root, text=True).strip()
    status = subprocess.check_output(["git", "status", "--porcelain", "--", "port/oracle"],
                                     cwd=root, text=True)
    manifest = {"kicad_pin": KICAD_PIN, "files": files, "overlay_revision": revision,
                "overlay_dirty_at_export": bool(status),
                "archive_sha256": hashlib.sha256(archive.read_bytes()).hexdigest()}
    (args.output_dir / "source-manifest.json").write_text(
        json.dumps(manifest, sort_keys=True, indent=2) + "\n", encoding="utf-8")
    print(f"Exported {len(files)} pinned files to {archive}")


if __name__ == "__main__":
    main()

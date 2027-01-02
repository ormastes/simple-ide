"""Reject Office product files in the IDE working tree. Run from the repo root."""
import os
from pathlib import PurePosixPath
import subprocess
import sys


def owned_by_office(path):
    parts = PurePosixPath(path.casefold()).parts
    for prefix in (("src",), ("src", "app"), ("packages",)):
        if parts[:len(prefix)] == prefix and len(parts) > len(prefix):
            name = parts[len(prefix)].split(".")[0]
            if name in {"office", "office_cli", "simple-office"}:
                return True
    return ((parts[:1] == ("src",) and any(part in {"office", "office_cli", "simple-office"} for part in parts[1:]))
            or (parts[:2] == ("platform", "desktop") and parts[-1] in {"word_frame.m", "build-mac-app.shs"})
            or parts[:3] == ("platform", "mobile", "tauri")
            or (parts[:1] == ("test",) and ("office" in parts[1:] or parts[-1].startswith("office_")))
            or parts[:3] == ("test", "fixtures", "jit_docx_image_restore"))


def main():
    root = subprocess.check_output(
        ["git", "rev-parse", "--show-toplevel"], text=True).strip()
    output = subprocess.check_output(
        ["git", "-C", root, "ls-files", "--cached", "--others", "--exclude-standard", "-z"])
    forbidden = sorted(path for raw in output.split(b"\0") if raw
                       for path in [os.fsdecode(raw)]
                       if owned_by_office(path) and os.path.lexists(os.path.join(root, path)))
    if forbidden:
        print("Office product files belong in ormastes/simple-office:", file=sys.stderr)
        for path in forbidden:
            print(f"  {path}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())

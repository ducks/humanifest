"""Prepare a calendar version; no publishing, Git operations or dependency updates."""
import argparse
import datetime
from pathlib import Path
import re
import subprocess
import tomllib

ROOT = Path(__file__).resolve().parent.parent

def next_version(current, today):
    prefix = today.strftime("%Y%m%d") + ".0."
    return prefix + str(int(current.rsplit(".", 1)[1]) + 1 if current.startswith(prefix) else 0)

def validate_version(value):
    if not re.fullmatch(r"[0-9]{8}\.0\.(0|[1-9][0-9]*)", value):
        raise ValueError("Version must be YYYYMMDD.0.N")
    datetime.datetime.strptime(value[:8], "%Y%m%d")
    return value

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version")
    args = parser.parse_args()
    manifest = ROOT / "cli/Cargo.toml"
    lock = ROOT / "cli/Cargo.lock"
    before, lock_before = manifest.read_bytes(), lock.read_bytes()
    current = tomllib.loads(before.decode())["package"]["version"]
    version = validate_version(args.version or next_version(current, datetime.datetime.now(datetime.timezone.utc).date()))
    if tuple(map(int, version.split('.'))) <= tuple(map(int, current.split('.'))):
        raise ValueError("New version must be greater than the current version")
    text, count = re.subn(r'^version = "' + re.escape(current) + r'"$', f'version = "{version}"', before.decode(), count=1, flags=re.M)
    if count != 1:
        raise ValueError("Cannot locate package version; no files changed")
    try:
        manifest.write_text(text)
        subprocess.run(["cargo", "check", "--offline", "--manifest-path", str(manifest)], check=True)
    except BaseException:
        manifest.write_bytes(before)
        lock.write_bytes(lock_before)
        raise
    print(f"Prepared {version}. Review and commit Cargo.toml/Cargo.lock, then run make release.")

if __name__ == "__main__":
    main()

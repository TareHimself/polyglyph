"""Fail unless a release tag names the version in Cargo.toml."""

import sys
import tomllib
from pathlib import Path

CARGO = Path(__file__).parent.parent / "Cargo.toml"


def main(tag: str) -> None:
    version = tomllib.loads(CARGO.read_text(encoding="utf-8"))["workspace"]["package"]["version"]
    if tag != f"v{version}":
        sys.exit(f"Tag {tag} does not match version {version} in Cargo.toml, expected v{version}")
    print(f"Tag {tag} matches version {version} in Cargo.toml")


if __name__ == "__main__":
    main(*sys.argv[1:])

import json
import subprocess
from importlib.metadata import metadata
from pathlib import Path

ROOT = Path(__file__).parent.parent
ON_GITHUB = "https://github.com/TareHimself/polyglyph/blob/main/"
LICENSE = "MIT OR Apache-2.0"


def test_users_can_pick_one_of_two_licenses() -> None:
    mit = (ROOT / "LICENSE-MIT").read_text(encoding="utf-8")
    apache = (ROOT / "LICENSE-APACHE").read_text(encoding="utf-8")
    assert mit.startswith("MIT License\n\nCopyright (c) 2026 Oyintare Ebelo\n")
    assert "Version 2.0, January 2004" in apache
    assert "END OF TERMS AND CONDITIONS" in apache
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    choice = f"[MIT]({ON_GITHUB}LICENSE-MIT) or [Apache-2.0]({ON_GITHUB}LICENSE-APACHE)"
    assert f"{choice}, whichever you prefer" in readme


def test_every_package_names_its_license() -> None:
    command = ["cargo", "metadata", "--no-deps", "--locked", "--format-version", "1"]
    output = subprocess.run(command, cwd=ROOT, check=True, capture_output=True, encoding="utf-8")
    crates = {crate["name"]: crate["license"] for crate in json.loads(output.stdout)["packages"]}
    assert crates == {"polyglyph": LICENSE, "polyglyph-python": LICENSE}
    assert metadata("polyglyph")["License-Expression"] == LICENSE

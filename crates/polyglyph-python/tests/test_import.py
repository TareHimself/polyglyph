import tomllib
from pathlib import Path

import polyglyph

CARGO = Path(__file__).parents[3] / "Cargo.toml"


def test_module_reports_its_version():
    version = tomllib.loads(CARGO.read_text(encoding="utf-8"))["workspace"]["package"]["version"]
    assert polyglyph.__version__ == version

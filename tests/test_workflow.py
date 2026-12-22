import json
import re

from conftest import ROOT

ONLY_LOCAL = "story"


def test_github_runs_the_local_checks() -> None:
    settings = json.loads((ROOT / "flow.json").read_text(encoding="utf-8"))
    local = [command for name, command in settings["commands"].items() if name != ONLY_LOCAL]
    workflow = (ROOT / ".github/workflows/checks.yml").read_text(encoding="utf-8")
    assert re.findall(r"^\s*(?:- )?run: (.+)$", workflow, re.MULTILINE) == local

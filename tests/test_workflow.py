import re
import subprocess

from conftest import ROOT, SETTINGS

ONLY_LOCAL = "story"
STATIC_CHECKS = ["build", "types", "lint", "unused", "size"]


def test_every_check_passes_with_the_settings_of_charter() -> None:
    assert set(SETTINGS["commands"]) == {*STATIC_CHECKS, "test", ONLY_LOCAL}
    folders = [folder["path"] for folder in SETTINGS["folders"]]
    for folder in [*folders, *SETTINGS["testPaths"]]:
        assert (ROOT / folder).is_dir(), folder
    for check in STATIC_CHECKS:
        subprocess.run(SETTINGS["commands"][check], cwd=ROOT, shell=True, check=True)


def test_github_runs_the_local_checks() -> None:
    local = [command for name, command in SETTINGS["commands"].items() if name != ONLY_LOCAL]
    workflow = (ROOT / ".github/workflows/checks.yml").read_text(encoding="utf-8")
    assert re.findall(r"^\s*(?:- )?run: (.+)$", workflow, re.MULTILINE) == local
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    assert "[.charter/config.json](.charter/config.json)" in readme

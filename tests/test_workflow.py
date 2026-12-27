import re
import subprocess

from conftest import ROOT, SETTINGS

ONLY_LOCAL = "story"
STATIC_CHECKS = ["build", "types", "lint", "unused", "size"]


def commands_on_github() -> list[str]:
    workflow = (ROOT / ".github/workflows/checks.yml").read_text(encoding="utf-8")
    return re.findall(r"^\s*(?:- )?run: (.+)$", workflow, re.MULTILINE)


def test_every_check_passes_with_the_settings_of_charter() -> None:
    assert set(SETTINGS["commands"]) == {*STATIC_CHECKS, "test", ONLY_LOCAL}
    folders = [folder["path"] for folder in SETTINGS["folders"]]
    for folder in [*folders, *SETTINGS["testPaths"]]:
        assert (ROOT / folder).is_dir(), folder
    for check in STATIC_CHECKS:
        subprocess.run(SETTINGS["commands"][check], cwd=ROOT, shell=True, check=True)


def test_github_runs_the_local_checks() -> None:
    local = [command for name, command in SETTINGS["commands"].items() if name != ONLY_LOCAL]
    assert commands_on_github() == local


def test_contributors_find_the_commands_that_github_runs() -> None:
    contributing = (ROOT / "CONTRIBUTING.md").read_text(encoding="utf-8")
    checks = re.search(r"^## Checks$.*?^```\n(.*?)^```$", contributing, re.DOTALL | re.MULTILINE)
    assert checks is not None
    assert checks[1].splitlines() == commands_on_github()

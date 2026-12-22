import json
import os
import shutil
import subprocess
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

import pytest

ROOT = Path(__file__).parent.parent
SETTINGS = json.loads((ROOT / ".charter/config.json").read_text(encoding="utf-8"))


@dataclass(frozen=True)
class ProjectCopy:
    root: Path

    def append(self, file: str, text: str) -> None:
        path = self.root / file
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open("a", encoding="utf-8", newline="\n") as opened:
            opened.write(text)

    def run(self, command: str | list[str]) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            command,
            cwd=self.root,
            shell=isinstance(command, str),
            env=os.environ | {"CARGO_TARGET_DIR": str(ROOT / "target" / "project-copies")},
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            encoding="utf-8",
        )


@pytest.fixture
def copy_project(tmp_path: Path) -> Callable[[str], ProjectCopy]:
    def copy(name: str) -> ProjectCopy:
        listed = subprocess.run(
            ["git", "ls-files", "-co", "--exclude-standard"],
            cwd=ROOT,
            check=True,
            capture_output=True,
            encoding="utf-8",
        )
        for file in filter(lambda file: (ROOT / file).is_file(), listed.stdout.splitlines()):
            target = tmp_path / name / file
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / file, target)
        return ProjectCopy(tmp_path / name)

    return copy

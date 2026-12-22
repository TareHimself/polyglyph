import json
from collections.abc import Callable
from dataclasses import dataclass

from conftest import ROOT, ProjectCopy

COMMANDS = json.loads((ROOT / "flow.json").read_text(encoding="utf-8"))["commands"]
LIBRARY = "crates/polyglyph/src/lib.rs"
LONG_FUNCTION = "pub fn long() {\n" + '    println!("line");\n' * 60 + "}\n"
COMPLEX_FUNCTION = (
    "#[must_use]\npub fn complex(n: u32) -> u32 {\n    let mut total = 0;\n"
    + "    if n > 1 && n < 9 { total += n; }\n" * 20
    + "    total\n}\n"
)


@dataclass(frozen=True)
class Mistake:
    name: str
    file: str
    text: str
    check: str
    message: str


MISTAKES = [
    Mistake("warning", LIBRARY, "\npub fn warns() {\n    let unused = 1;\n}\n", "lint", "unused variable"),
    Mistake("private", LIBRARY, "\nfn never_called() {}\n", "lint", "never used"),
    Mistake("long", LIBRARY, "\n" + LONG_FUNCTION, "size", "too many lines"),
    Mistake("complex", LIBRARY, "\n" + COMPLEX_FUNCTION, "size", "cognitive complexity"),
    Mistake(
        "dependency",
        "crates/polyglyph/Cargo.toml",
        'pyo3 = "0.30.1"\n',
        "unused",
        "unused_dependencies",
    ),
]


def test_each_planted_mistake_fails_its_check(copy_project: Callable[[str], ProjectCopy]) -> None:
    clean = copy_project("clean")
    for check in {mistake.check for mistake in MISTAKES}:
        result = clean.run(COMMANDS[check])
        assert result.returncode == 0, result.stdout

    for mistake in MISTAKES:
        project = copy_project(mistake.name)
        project.append(mistake.file, mistake.text)
        project.run(["cargo", "update", "--workspace", "--offline"]).check_returncode()
        result = project.run(COMMANDS[mistake.check])
        assert result.returncode != 0, f"{mistake.name} passed: {result.stdout}"
        assert mistake.message in result.stdout

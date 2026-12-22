import sys
from collections.abc import Callable

from conftest import ProjectCopy

PYTHON_TESTS = "tests/test_planted.py"
RUST_TESTS = "crates/polyglyph/tests/planted.rs"


def test_story_runs_exactly_one_test(copy_project: Callable[[str], ProjectCopy]) -> None:
    project = copy_project("story")
    project.append(PYTHON_TESTS, "def test_good(): pass\ndef test_bad(): assert False\n")
    project.append(RUST_TESTS, "#[test]\nfn good() {}\n#[test]\nfn bad() { panic!() }\n")

    def passes(file: str, name: str) -> bool:
        return project.run([sys.executable, "scripts/story.py", file, name]).returncode == 0

    assert passes(PYTHON_TESTS, "test_good")
    assert not passes(PYTHON_TESTS, "test_bad")
    assert not passes(PYTHON_TESTS, "test_goo")
    assert passes(RUST_TESTS, "good")
    assert not passes(RUST_TESTS, "bad")
    assert not passes(RUST_TESTS, "goo")

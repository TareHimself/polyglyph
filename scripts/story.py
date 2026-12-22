"""Run one Rust or Python test and fail unless exactly that one test passed."""

import re
import subprocess
import sys
from pathlib import Path

PYTEST_ONE_PASSED = re.compile(r"^1 passed(, \d+ warnings?)? in ", re.MULTILINE)
CARGO_PASSED = re.compile(r"^test result: ok\. (\d+) passed", re.MULTILINE)


def run(command: list[str]) -> subprocess.CompletedProcess[str]:
    result = subprocess.run(command, capture_output=True, encoding="utf-8")
    print(result.stdout, result.stderr, sep="\n")
    return result


def python_test_passed(file: str, name: str) -> bool:
    result = run([sys.executable, "-m", "pytest", "-q", f"{file}::{name}"])
    return result.returncode == 0 and bool(PYTEST_ONE_PASSED.search(result.stdout))


def rust_test_passed(file: str, name: str) -> bool:
    target = Path(file).stem
    command = ["cargo", "test", "--workspace", "--all-features", "--locked"]
    result = run([*command, "--test", target, "--", "--exact", name])
    passed = sum(int(count) for count in CARGO_PASSED.findall(result.stdout))
    return result.returncode == 0 and passed == 1


RUNNERS = {".py": python_test_passed, ".rs": rust_test_passed}


def main(file: str, name: str) -> None:
    if not RUNNERS[Path(file).suffix](file, name):
        sys.exit(f"Expected exactly one passing test called {name!r} in {file}")


if __name__ == "__main__":
    main(*sys.argv[1:])

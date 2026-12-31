import json
import os
import re
import subprocess
import sys
import tarfile
import tomllib
import zipfile
from dataclasses import dataclass
from email.message import Message
from email.parser import BytesParser
from pathlib import Path

import pytest

from conftest import ROOT
from test_docs import FILE_ADDRESS, README, links, read

BINDINGS = ROOT / "crates/polyglyph-python"
LICENSES = [
    "LICENSE-MIT",
    "LICENSE-APACHE",
    "THIRD-PARTY-LICENSES.md",
    "HYPHENATION-LICENSES.txt",
]
NOT_NEEDED_BESIDE_MIT = {"LICENSE-APACHE", "LICENSE-ZLIB"}
VERSION = tomllib.loads(read(ROOT / "Cargo.toml"))["workspace"]["package"]["version"]
PLATFORMS = {
    "windows-latest",
    "windows-11-arm",
    "macos-latest",
    "macos-15-intel",
    "ubuntu-latest",
    "ubuntu-24.04-arm",
}
ONLY_FOR_TAGS = "\n    if: github.ref_type == 'tag'\n"


@dataclass(frozen=True)
class Packages:
    source: Path
    wheel: Path

    def files_in_wheel(self) -> dict[str, bytes]:
        with zipfile.ZipFile(self.wheel) as wheel:
            return {name: wheel.read(name) for name in wheel.namelist()}

    def licenses(self) -> dict[str, str]:
        return {
            Path(name).name: content.decode()
            for name, content in self.files_in_wheel().items()
            if "/licenses/" in name
        }

    def pypi_page(self) -> Message:
        [metadata] = [
            content for name, content in self.files_in_wheel().items() if name.endswith("/METADATA")
        ]
        return BytesParser().parsebytes(metadata)


@dataclass(frozen=True)
class Library:
    name: str
    version: str
    license: str
    folder: Path

    def license_files(self) -> list[Path]:
        found = [
            file
            for file in self.folder.rglob("*")
            if re.match(r"(un)?licen[cs]e|copying|notice", file.name, re.IGNORECASE)
        ]
        if (self.folder / "LICENSE-MIT").is_file() and re.search(r" OR |/", self.license):
            return [file for file in found if file.name not in NOT_NEEDED_BESIDE_MIT]
        return found


def cargo(*arguments: str) -> str:
    command = ["cargo", *arguments, "--locked"]
    finished = subprocess.run(
        command, cwd=ROOT, check=True, stdout=subprocess.PIPE, encoding="utf-8"
    )
    return finished.stdout


def bundled_libraries() -> list[Library]:
    of_the_package = ["--package", "polyglyph-python", "--edges", "normal", "--target", "all"]
    tree = cargo("tree", *of_the_package, "--prefix", "none", "--format", "{p}")
    bundled = set(re.findall(r"^(\S+) v(\S+)", tree, re.MULTILINE))
    known = json.loads(cargo("metadata", "--format-version", "1"))["packages"]
    return [
        Library(
            package["name"],
            package["version"],
            package["license"],
            Path(package["manifest_path"]).parent,
        )
        for package in known
        if (package["name"], package["version"]) in bundled
        and not package["name"].startswith("polyglyph")
    ]


def words(text: str) -> str:
    return " ".join(re.findall(r"\w+", text.lower()))


@pytest.fixture(scope="module")
def packages(tmp_path_factory: pytest.TempPathFactory) -> Packages:
    folder = tmp_path_factory.mktemp("packages")
    subprocess.run(
        ["uv", "build", str(BINDINGS), "--out-dir", str(folder)],
        env=os.environ | {"CARGO_TARGET_DIR": str(ROOT / "target" / "packages")},
        check=True,
    )
    [source] = folder.glob("*.tar.gz")
    [wheel] = folder.glob("*.whl")
    return Packages(source, wheel)


def jobs() -> dict[str, str]:
    workflow = read(ROOT / ".github/workflows/release.yml")
    _, listed = workflow.split("\njobs:\n")
    parts = re.split(r"^  (\w+):\n", listed, flags=re.MULTILINE)[1:]
    return dict(zip(parts[::2], ("\n" + body for body in parts[1::2]), strict=True))


def jobs_before(job: str) -> set[str]:
    needs = re.search(r"^    needs: (.+)$", jobs()[job], re.MULTILINE)
    direct = re.findall(r"\w+", needs[1]) if needs else []
    return set(direct).union(*(jobs_before(earlier) for earlier in direct))


def test_the_wheel_runs_the_readme_example_without_rust(packages: Packages) -> None:
    environment = ["uv", "run", "--isolated", "--no-project", "--no-build", "--python", "3.12"]
    example = "tests/test_docs.py::test_the_readme_example_draws_the_text"
    subprocess.run(
        [*environment, "--with", str(packages.wheel), "--with", "pytest", "pytest", example],
        cwd=ROOT,
        check=True,
    )


def test_the_source_package_is_enough_to_build_a_wheel(
    packages: Packages, tmp_path: Path
) -> None:
    subprocess.run(
        ["uv", "build", "--wheel", str(packages.source), "--out-dir", str(tmp_path)],
        env=os.environ | {"CARGO_TARGET_DIR": str(ROOT / "target" / "packages")},
        check=True,
    )
    [wheel] = tmp_path.glob("*.whl")
    built = Packages(packages.source, wheel).files_in_wheel()
    assert built["polyglyph/__init__.pyi"].decode() == read(BINDINGS / "polyglyph.pyi")
    assert "polyglyph/py.typed" in built
    with tarfile.open(packages.source) as source:
        names = {name.partition("/")[2] for name in source.getnames()}
    assert {"README.md", "Cargo.lock", *LICENSES} <= names


def test_the_package_contains_every_license(packages: Packages) -> None:
    shipped = packages.licenses()
    assert set(shipped) == set(LICENSES)
    assert shipped["LICENSE-MIT"] == read(ROOT / "LICENSE-MIT")
    assert shipped["LICENSE-APACHE"] == read(ROOT / "LICENSE-APACHE")

    libraries = bundled_libraries()
    sections = re.split(r"^## .+$", shipped["THIRD-PARTY-LICENSES.md"], flags=re.MULTILINE)[1:]
    covered: set[tuple[str, str]] = set()
    for section in sections:
        users, text = section.split("```text\n")
        assert len(text) > 500
        covered.update(re.findall(r"^- (\S+) (\S+)$", users, re.MULTILINE))
    assert covered == {(library.name, library.version) for library in libraries}

    [hypher] = [library for library in libraries if library.name == "hypher"]
    languages = {trie.stem for trie in (hypher.folder / "tries").glob("*.bin")}
    assert languages
    licensed = re.findall(r"`tries/(\w+)\.bin`", shipped["HYPHENATION-LICENSES.txt"])
    assert set(licensed) == languages


def test_no_license_file_of_a_bundled_library_is_missing(packages: Packages) -> None:
    shipped = words("\n".join(packages.licenses().values()))
    for library in bundled_libraries():
        files = library.license_files()
        assert files, library.name
        for file in files:
            assert words(read(file)) in shipped, file


def test_the_pypi_page_shows_the_readme(packages: Packages) -> None:
    page = packages.pypi_page()
    assert page["Name"] == "polyglyph"
    assert page["Version"] == VERSION
    assert page["Description-Content-Type"].startswith("text/markdown")
    description = page.get_payload(decode=True)
    assert isinstance(description, bytes)
    assert description.decode().strip() == read(README).strip()
    for link in links(README):
        assert link.startswith("https://"), link
        in_repository = FILE_ADDRESS.sub("", link)
        assert in_repository == link or (ROOT / in_repository).is_file(), link


def test_a_tag_has_to_name_the_version() -> None:
    def check(tag: str) -> subprocess.CompletedProcess[str]:
        command = [sys.executable, "scripts/check_tag.py", tag]
        return subprocess.run(command, cwd=ROOT, capture_output=True, encoding="utf-8")

    assert check(f"v{VERSION}").returncode == 0
    for wrong in [VERSION, f"v{VERSION}1", "v9.9.9", ""]:
        refused = check(wrong)
        assert refused.returncode != 0, wrong
        assert f"expected v{VERSION}" in refused.stderr


def test_a_pull_request_tests_all_platforms_and_publishes_nothing() -> None:
    platforms = re.findall(r"^          - (\S+)$", jobs()["wheel"], re.MULTILINE)
    assert set(platforms) == PLATFORMS
    assert "for python in 3.12 3.15;" in jobs()["wheel"]
    for name, job in jobs().items():
        publishes = "gh-action-pypi-publish" in job or "id-token" in job
        guarded = [step for step in {name, *jobs_before(name)} if ONLY_FOR_TAGS in jobs()[step]]
        assert guarded or not publishes, name


def test_a_release_is_tried_on_testpypi_before_pypi() -> None:
    assert jobs_before("testpypi") == {"version", "checks", "source", "wheel"}
    assert jobs_before("pypi") == {"version", "checks", "source", "wheel", "testpypi", "trial"}
    assert "check_tag.py" in jobs()["version"]
    assert "uses: ./.github/workflows/checks.yml" in jobs()["checks"]
    assert "\n    environment: testpypi\n" in jobs()["testpypi"]
    assert "https://test.pypi.org/legacy/" in jobs()["testpypi"]
    assert "\n    environment: pypi\n" in jobs()["pypi"]
    assert "repository-url" not in jobs()["pypi"]


def test_contributors_learn_how_to_release() -> None:
    contributing = read(ROOT / "CONTRIBUTING.md")
    releasing = re.search(r"^## Releasing$(.*?)^## ", contributing, re.DOTALL | re.MULTILINE)
    assert releasing is not None
    for needed in ["Cargo.toml", "Cargo.lock", "git push origin v", "TestPyPI", "approve `pypi`"]:
        assert needed in releasing[1], needed

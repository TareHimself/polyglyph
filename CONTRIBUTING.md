# Contributing

You need [Rust](https://rustup.rs) and [uv](https://docs.astral.sh/uv/).

| Folder | What it holds |
|---|---|
| `crates/polyglyph` | The Rust library |
| `crates/polyglyph-python` | The Python bindings, built with maturin |
| `docs` | Documentation |
| `tests` | Tests for the docs, licenses and CI setup |

## Checks

GitHub runs these commands on each pull request:

```
cargo build --workspace --all-features --locked
cargo check --workspace --all-targets --all-features --locked
cargo fmt --all --check && cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo check --workspace --all-features --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D clippy::too_many_lines -D clippy::cognitive_complexity
cargo test --workspace --all-features --locked && uv run --locked --project crates/polyglyph-python pytest crates/polyglyph-python/tests tests
```

The same commands are in [.charter/config.json](.charter/config.json), along with the rules for which folder may import which.

To run a single Rust or Python test:

```
uv run --locked --project crates/polyglyph-python python scripts/story.py crates/polyglyph-python/tests/test_import.py test_module_reports_its_version
```

## Releasing

A release starts with a tag, named after the version in `Cargo.toml` with a `v` in front.

1. In a pull request, set the new `version` in [Cargo.toml](Cargo.toml) and run `cargo check` so that `Cargo.lock` follows. The first release skips this step.
2. After the merge, tag that commit on `main`:

   ```
   git tag v0.1.0
   git push origin v0.1.0
   ```

3. GitHub builds and tests the packages, uploads them to [TestPyPI](https://test.pypi.org/project/polyglyph/), and runs the README example with that upload.
4. The run then waits for you. Open it under [Actions](https://github.com/TareHimself/polyglyph/actions/workflows/release.yml) and approve `pypi` to publish the same files on PyPI.

Neither site takes the same version twice, even if you delete it. If the packages turn out wrong after the upload to TestPyPI, fix them and release the next version.

## Licenses

Contributions are licensed under both [MIT](LICENSE-MIT) and [Apache-2.0](LICENSE-APACHE). The Python package has its own copies of both files in `crates/polyglyph-python`, so change them together.

It also contains compiled code from other Rust libraries, whose license texts are in [THIRD-PARTY-LICENSES.md](crates/polyglyph-python/THIRD-PARTY-LICENSES.md). After you add or update a dependency, install [cargo-about](https://github.com/EmbarkStudios/cargo-about) and make that file again:

```
cargo about generate --locked --config about.toml --manifest-path crates/polyglyph-python/Cargo.toml --output-file crates/polyglyph-python/THIRD-PARTY-LICENSES.md about.hbs
```

The word lists for hyphenation have licenses of their own, in [HYPHENATION-LICENSES.txt](crates/polyglyph-python/HYPHENATION-LICENSES.txt). That file is an exact copy of [`NOTICE`](https://github.com/typst/hypher/blob/main/NOTICE) from the `hypher` library. Copy it again whenever you update `hypher`.

The test fonts are under the SIL Open Font License: [Comic Neue](crates/polyglyph/tests/fonts/OFL-ComicNeue.txt), [Noto Sans](crates/polyglyph/tests/fonts/OFL-NotoSans.txt), [Noto Sans KR](crates/polyglyph/tests/fonts/OFL-NotoSansKR.txt), [Noto Sans JP](crates/polyglyph/tests/fonts/OFL-NotoSansJP.txt), [Noto Sans Arabic](crates/polyglyph/tests/fonts/OFL-NotoSansArabic.txt) and [Noto Sans Hebrew](crates/polyglyph/tests/fonts/OFL-NotoSansHebrew.txt). The Noto fonts are subsets with only the letters the tests use.

# Contributing

You need [Rust](https://rustup.rs) and [uv](https://docs.astral.sh/uv/).

| Folder | What it holds |
|---|---|
| `crates/polyglyph` | The Rust library: fits text in a shape and draws it |
| `crates/polyglyph-python` | The Python bindings, built with maturin |
| `docs` | The pages that the README links to |
| `tests` | Tests of the project itself, such as its docs and checks |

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

[.charter/config.json](.charter/config.json) lists the same commands, and which folder may import which.

Run one Rust or Python test by name:

```
uv run --locked --project crates/polyglyph-python python scripts/story.py crates/polyglyph-python/tests/test_import.py test_module_reports_its_version
```

## Licenses

Contributions come under both [MIT](LICENSE-MIT) and [Apache-2.0](LICENSE-APACHE).

The test fonts have their own license, the SIL Open Font License: [Comic Neue](crates/polyglyph/tests/fonts/OFL-ComicNeue.txt), [Noto Sans](crates/polyglyph/tests/fonts/OFL-NotoSans.txt), [Noto Sans KR](crates/polyglyph/tests/fonts/OFL-NotoSansKR.txt), [Noto Sans JP](crates/polyglyph/tests/fonts/OFL-NotoSansJP.txt), [Noto Sans Arabic](crates/polyglyph/tests/fonts/OFL-NotoSansArabic.txt) and [Noto Sans Hebrew](crates/polyglyph/tests/fonts/OFL-NotoSansHebrew.txt). The five Noto fonts are cut down to the letters that the tests use.

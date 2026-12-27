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

## Licenses

Contributions are licensed under both [MIT](LICENSE-MIT) and [Apache-2.0](LICENSE-APACHE).

The test fonts are under the SIL Open Font License: [Comic Neue](crates/polyglyph/tests/fonts/OFL-ComicNeue.txt), [Noto Sans](crates/polyglyph/tests/fonts/OFL-NotoSans.txt), [Noto Sans KR](crates/polyglyph/tests/fonts/OFL-NotoSansKR.txt), [Noto Sans JP](crates/polyglyph/tests/fonts/OFL-NotoSansJP.txt), [Noto Sans Arabic](crates/polyglyph/tests/fonts/OFL-NotoSansArabic.txt) and [Noto Sans Hebrew](crates/polyglyph/tests/fonts/OFL-NotoSansHebrew.txt). The Noto fonts are subsets with only the letters the tests use.

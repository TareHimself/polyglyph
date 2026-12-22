# Polyglyph

Fit and draw text inside any shape. A Rust library with Python bindings.

Nothing is implemented yet: this is the project skeleton.

| Crate | What it does |
|---|---|
| `crates/polyglyph` | Text layout, and drawing behind a `render` feature |
| `crates/polyglyph-python` | Python bindings, built with maturin |

## Checks

[flow.json](flow.json) lists every check and which folder may import which. GitHub runs the same commands on each pull request.

```
cargo build --workspace --all-features --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
uv run --locked --project crates/polyglyph-python pytest crates/polyglyph-python/tests tests
```

Run one Rust or Python test by name:

```
uv run --locked --project crates/polyglyph-python python scripts/story.py crates/polyglyph-python/tests/test_import.py test_module_reports_its_version
```

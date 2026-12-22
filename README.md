# Polyglyph

Fit and draw text inside any shape. A Rust library with Python bindings.

Nothing is implemented yet: this is the project skeleton.

| Crate | What it does |
|---|---|
| `crates/polyglyph` | Text layout. Drawing is behind the `render` feature |
| `crates/polyglyph-python` | Python bindings, built with maturin |

## Build and test

```
cargo test --workspace
cd crates/polyglyph-python
uv run pytest
```

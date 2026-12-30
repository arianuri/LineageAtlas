# Contributing to LineageAtlas

Contributions are welcome! Whether you want to add a historical dynasty, fix a layout edge case, or refine the Windows 11 Mica UI, here is how to get started.

## Adding a Curated Dynasty

1. Add a JSON file under `assets/data/houses/<dynasty-id>.json` matching the existing schema (see `assets/data/houses/mughal.json`).
2. Register the file with `include_str!` inside `EMBEDDED_HOUSES` in `src/core/loader.rs`.
3. Optionally add cross-house historical links in `assets/data/cross_house_bridges.json`.
4. Run `cargo test --release` to verify schema integrity, biological cycle detection, and zero layout overlaps.

## Development Workflow

```powershell
# Run tests
cargo test --release

# Build optimized release binary
cargo build --release

# Compile Inno Setup installer (requires Inno Setup 6)
iscc installer\LineageAtlas.iss
```

## Pull Requests

- Keep UI changes aligned with the native Windows 11 Fluent Mica aesthetic (`Segoe UI Variable` + `Segoe Fluent Icons` + neutral translucent surfaces).
- Ensure `window.request_animation_frame()` is only called during `render()`/`tick()` (calling it inside event handlers panics in `gpui 0.3.0`).
- Include before/after screenshots for UI changes.

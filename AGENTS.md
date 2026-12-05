# Models Viewer

A 3D gallery of 61 open models for Gizlet handhelds, in Rust + raylib. Setup, controls, environment variables and key files are in [README.md](README.md).

## Commands

Run these from the repository root. `./scripts/dev.sh test` must pass before each commit. Also run `./scripts/dev.sh package` after changing the build, packaging, assets, or `gizlet.toml`.

| Command | Does |
| --- | --- |
| `./scripts/dev.sh run` | Runs the desktop app with keyboard, mouse and gamepad input; add `--release` for full speed |
| `./scripts/dev.sh build` | Builds the desktop executable with the committed `Cargo.lock` |
| `./scripts/dev.sh test` | Loads every bundled model and checks the catalog, animation sampling, mesh splitting, controls and settings |
| `./scripts/dev.sh package` | Writes the Gizlet OS `.gzl` to `dist/`; needs zig and `GIZLET_RAYLIB_LIB` |
| `./scripts/dev.sh package TARGET...` | Writes the Windows or macOS `.gzl` packages declared in `gizlet.toml` to `dist/`, on a host that can build them |

Also keep `cargo clippy --all-targets` and `cargo fmt --check` clean.

## Gizlet rules

- `gizlet.toml` describes the app for the Store and devices, as the [format specification](https://github.com/gizlet/gizlet/blob/main/docs/gizlet-toml.md) defines. Keep `id`, the package targets, and the save layout compatible with released versions.
- Every push to `main` publishes `<version>-dev.<run number>` to the Store's dev channel. Push `v<version>` on a commit in `main` to publish the stable release, then raise `version` in a pull request. Keep `version` plain, without a `-` or `+` suffix.
- Design for the R36S: a 640×480 screen, every screen usable with the D-pad, A, and B, and keyboard equivalents on desktop. Confirm and back follow the Launcher's A/B setting in `GIZLET_SWAP_AB`.
- Read keys, controllers and handheld buttons through `gizlet-device-input` (in `src/input.rs`), which applies `GIZLET_INPUT_CONFIG` on desktops and `GIZLET_SWAP_AB` on handhelds, and never binds reserved keys (Escape, Tab, F1–F12, modifiers). Do not add key tables of its own.
- Keep saves and app state under `GIZLET_SAVE_DIR`. Choose localized text from `GIZLET_LANG`: every string in `src/text.rs` has Chinese and English.
- Keep handheld-only features (such as `gizlet-device-input/evdev` and `raylib-sys/nobuild`) behind the `gizlet-os` feature and handheld-only code behind `cfg(all(target_os = "linux", feature = "gizlet-os"))`, and find assets beside the executable, so the Windows and macOS packages keep building.
- Mind the Mali-G31's budget: the stage submits at most 37,000 triangles a frame, under the 40,000-triangle limit with the interface. Measure with `MODELSVIEWER_TIMING=1` on a handheld before and after changing rendering.
- Ship only code and assets the project may redistribute. Record each third-party asset in `ASSETS.md` and keep the license notices of copied code.
- `assets/models/`, `assets/models/catalog.json` and `ASSETS.md` come from `tools/models/build.mjs`; change the pipeline, not its output. After changing fonts, interface strings or the catalog, run the README's font layout check with and without a Runtime `GIZLET_FONT_DIR`.
- Keep `README.md` and this file current when commands, controls, structure, or rules change.

Checked against [gizlet/skill](https://github.com/gizlet/skill) at `ea5748ad84baaaebfb0a406988b0a647023a8294`. Use its migration guide to adopt newer conventions.

# Models Viewer · 模型展馆

A pocket gallery of open 3D models for [Gizlet OS](https://github.com/gizlet/os) handhelds such as the R36S, written in Rust with raylib. It shows 77 models from [Gizlet Models](https://github.com/gizlet/models), Khronos, Poly Haven, KayKit, Google Research and NVIDIA, all CC0 or CC BY 4.0. You can browse them by category, then turn, zoom and animate each one on a lit stage and see who made it.

The Store ships it for Gizlet OS handhelds (`aarch64-unknown-linux-gnu`, `lite`) and, through the Gizlet Launchers for Windows and macOS, for Windows x64, macOS on Apple silicon and macOS on Intel (`full`).

![The gallery](store/screenshots/gallery.png)

| Flight Helmet | Knight, with its credits | Mage in wireframe |
| --- | --- | --- |
| ![Flight Helmet](store/screenshots/helmet.png) | ![Knight](store/screenshots/knight-info.png) | ![Mage](store/screenshots/mage-wireframe.png) |

## What it does

| | |
| --- | --- |
| Gallery | Eight categories, from characters and vehicles to food and art. Every card shows a picture rendered by the app itself |
| Stage | A key, fill and rim light that follow the camera, a sky-to-floor ambient, a studio reflection, filmic tone mapping and the model's shadow on a floor that fades into the backdrop |
| Styles | Studio, clay, wireframe and normals |
| Animation | glTF skins and clips play on the GPU, with a short cross-fade between clips |
| Switching | L and R slide the model off the stage and the next one in from the side it lies on |
| Credits | Authors, license, source, size, triangles, vertices, materials, textures, joints, animations, file size and the changes made for the handheld, in Chinese and English |

## Models and licenses

In Characters, use L and R to compare Shared Head, Ribbon and the four CityCart drivers at eye level. All six portraits use the same VRoid face. The gallery shows the default expression. [Gizlet Models](https://github.com/gizlet/models) includes the editable Blender files and the expression controls for Shared Head. Wind Courier, Minnow and Skipper from Windbell Isle appear in Characters, and Whale Wing appears in Gadgets.

In Vehicles, start with Kart Base and compare the body kits on Aurora 02, Gale and Blaze GT. Turn City Bike 199 to see the spokes and front basket, then try the wireframe view on Coupe 86.

Every model is CC0 1.0 or CC BY 4.0. [ASSETS.md](ASSETS.md) lists each one with its authors, source, license and the changes made for the handheld. The app shows the same credits on each model's information panel.

[`tools/models/sources.mjs`](tools/models/sources.mjs) lists the models with their pinned source revisions. [`tools/models/build.mjs`](tools/models/build.mjs) downloads them, checks each license at its source, and records the SHA-256 of every download in `sources.lock.json`. It then writes the handheld copies to `assets/models/`. Each copy is a single GLB with textures of at most 512 px; static meshes are simplified to 16,000 triangles, and unused props and animations are removed. It also writes the app's `catalog.json` and `ASSETS.md`.

```sh
cd tools/models
npm ci
node --test build.test.mjs
npm run build                 # every model
npm run build -- fox          # models with "fox" in their IDs
npm run build -- --gizlet     # only Gizlet Models, after changing its pinned revision
cd ../..
```

Then refresh the card pictures:

```sh
MODELSVIEWER_THUMBS=assets/thumbs cargo run --release
```

## Run on a desktop

| Host | Requirements |
| --- | --- |
| macOS, Linux | [rustup](https://rustup.rs) with Rust 1.88 or newer, and CMake (raylib-sys builds raylib for the desktop). Linux also needs the X11 and OpenGL development headers |
| Windows | rustup with the `x86_64-pc-windows-msvc` toolchain, Visual Studio's C++ tools, CMake, [LLVM](https://llvm.org) for bindgen's libclang (set `LIBCLANG_PATH`, such as `C:\Program Files\LLVM\bin`), and Git Bash to run `scripts/dev.sh` |

On Windows, `.cargo/config.toml` links the C runtime statically, so the app needs no Visual C++ redistributable.

```sh
./scripts/dev.sh run --release
```

| Keys | Button | Gallery | Viewer |
| --- | --- | --- | --- |
| Arrows or WASD | D-pad / stick | Choose | Turn and tilt |
| Space, Enter or K | A | View | Auto-rotate on or off |
| Backspace or J | B | — | Back |
| Q / E | L / R | Category | Previous or next model |
| Z / C, mouse wheel | L2 / R2 | | Zoom |
| R / F | Right stick up and down | | Zoom |
| I | X | | Information panel |
| U | Y | | Style |
| O | Select | | Next animation |
| P | Start | About | Reset the view |

The mouse turns the model when dragged. Press Fn to leave on Gizlet OS. On a desktop, close the window.

These are the default keys and controller buttons from [gizlet/device-input](https://github.com/gizlet/device-input). Escape, Tab, F1–F12 and modifier keys are reserved for the system and are never bound. Gizlet for Windows and macOS can change them, and the sticks' dead zones, under **Settings → Controllers**, and pass the change in `GIZLET_INPUT_CONFIG` as the [input guide](https://github.com/gizlet/skill/blob/main/skills/gizlet-dev/references/desktop-input.md) describes.

Hold L2 and press X (`Z` + `I` on desktop) to toggle the performance panel. It shows the recent frame rate and its cap, the slowest frame, average timing for CPU update and draw submission, presentation and frame pacing, and peak stage and shadow triangles. The frame-time graph keeps 48 frames and highlights those above 33.3 ms.

| Variable | Effect |
| --- | --- |
| `GIZLET_LANG=en` | English (Simplified Chinese otherwise) |
| `GIZLET_FONT_DIR` | Directory containing the Runtime's Gizlet Sans Regular and Bold. Gizlet OS sets this automatically. Without a usable pair, rayui uses its bundled Inter, Space Grotesk and Droid Sans Fallback |
| `GIZLET_INPUT_CONFIG` | A Gizlet Launcher's key and controller mapping file; with it, `GIZLET_SWAP_AB` does not apply |
| `GIZLET_SWAP_AB=1` | Swap A and B |
| `GIZLET_SAVE_DIR` | Where the style, auto-rotate and last model are kept (`./save` otherwise) |
| `MODELSVIEWER_WINDOW=WxH` | Desktop window size (960x720 by default) |
| `MODELSVIEWER_MSAA=0/1` | Toggle 4× multisampling. Off by default on Gizlet OS, on where available on desktops |
| `MODELSVIEWER_FPS=N` | Cap motion at up to 49 FPS. Still frames are capped at 20 FPS or the configured limit, whichever is lower |
| `MODELSVIEWER_TIMING=1` | Log each model's read and upload times and drawn triangles, then the viewer's frame rate and timing by phase once models have faded in, and peak stage triangles |
| `MODELSVIEWER_PERF=0/1` | Hide or show the performance panel. On by default on Gizlet OS |
| `MODELSVIEWER_QUALITY=full` | Use desktop lighting, projected shadows and full model detail on Gizlet OS; `handheld` uses the handheld renderer on a desktop |
| `MODELSVIEWER_SCALE=0.5..1` | Set the live 3D render scale. Defaults to 0.75 on Gizlet OS and 1 on desktop |
| `MODELSVIEWER_PRESS=A@1,R1@2.5` | Press buttons at those seconds; with `MODELSVIEWER_SECONDS=N` and `MODELSVIEWER_HIDDEN=1` for scripted runs |
| `MODELSVIEWER_CAPTURE=FILE.png` | Render one frame and exit: `MODELSVIEWER_SCENE` is `gallery`, `viewer`, `info`, `about`, `cover` or `icon`, with `MODELSVIEWER_MODEL`, `MODELSVIEWER_TAB`, `MODELSVIEWER_STYLE`, `MODELSVIEWER_AT` and `MODELSVIEWER_SIZE` (1280x960) |

```sh
./scripts/dev.sh test
```

The tests load every bundled model and check its catalog entry. They also cover animation sampling, mesh splitting, controls and settings. On a desktop with a display, run `MODELSVIEWER_CHECK_FONT_LAYOUT=1 MODELSVIEWER_HIDDEN=1 ./scripts/dev.sh run` to check the active font atlases, catalog glyphs, wrapping, and truncation. Run it with `GIZLET_FONT_DIR` unset for the bundled fonts and with it pointing to a Runtime's `share/fonts` for Gizlet Sans.

## Package for Windows and macOS

`./scripts/dev.sh package TARGET...` builds the named desktop targets and writes `dist/io.gizlet.modelsviewer-VERSION-TARGET-full.gzl`, with the app folder beside it in `dist/modelsviewer-TARGET/`. Each package holds the executable in `bin/`, the models and card pictures in `assets/`, and the license notices. Packaging needs Python 3.11 or newer. macOS ships 3.9, so set `PYTHON` to a newer interpreter's path, for example `PYTHON=$(uv python find 3.12)`.

```sh
# On Windows, in Git Bash
PYTHON=python ./scripts/dev.sh package x86_64-pc-windows-msvc

# On a Mac
rustup target add aarch64-apple-darwin x86_64-apple-darwin
./scripts/dev.sh package aarch64-apple-darwin x86_64-apple-darwin
```

A target the host cannot build fails before anything is built. To try a package, run its `bin/modelsviewer` from the app folder with `GIZLET_SAVE_DIR` and `GIZLET_LANG` set, as the Launchers do.

## Run on Gizlet OS

On the device the app links Gizlet runtime 1's `libraylib.so.600`, built for DRM with OpenGL ES 3.0, and reads the handheld's buttons from evdev through `gizlet-device-input`. Install Python 3.11 or newer (or point `PYTHON` at one), [zig](https://ziglang.org) 0.17.1 and the Rust `aarch64-unknown-linux-gnu` target, and build runtime 1's raylib in [gizlet/os](https://github.com/gizlet/os) at the revision CI pins, `3f37329e22f0c1052c000d79c960bd243a46e3b2`, with `bazel build --config=r36s //runtime:raylib`. The package builds on macOS or Linux; zig cross-compiles and links it.

```sh
GIZLET_RAYLIB_LIB=/path/to/folder/with/libraylib.so ./scripts/dev.sh package
scp dist/io.gizlet.modelsviewer-0.4.4-aarch64-unknown-linux-gnu-lite.gzl root@DEVICE:/tmp/
ssh root@DEVICE 'gizlet install /tmp/io.gizlet.modelsviewer-0.4.4-aarch64-unknown-linux-gnu-lite.gzl'
```

The handheld package is about 24 MB. The executable takes 2.1 MB, with most of the remaining space used by models and their pictures. Models are read and decoded on a worker thread, so the interface keeps moving while one loads. Only one model is held in memory at a time.

The stage submits at most 37,000 triangles per frame, including the floor and shadow, leaving room for the 2D interface under the 40,000-triangle limit. Projected shadows update at up to 16 FPS and are reused between updates. Models too dense for a projected shadow use a soft contact shadow and keep their full surface detail. On multicore systems a worker prepares model transforms and sorts transparent parts while the main thread draws the shadow and interface and submits GPU commands.

The handheld renderer draws the 3D stage at 480×360 on the 640×480 panel, then draws text and controls at the panel's native resolution. It lights surfaces without normal maps, approximates studio reflections, and uses a contact shadow instead of the projected one. Desktop viewing and captures use full-quality rendering by default.

### Performance on the R36S

On the R36S's Mali-G31 (Panfrost, Mesa 25.0), rasterizing a model costs about the same per triangle whatever its shader or textures: with a flat single-colour shader the marble bust still took 57 ms of GPU time a frame at 640×480, and drawing half its triangles halved that. So the handheld simplifies models above 10,000 triangles as they load, with meshoptimizer's simplifier (through `meshopt-rs`), keeping texture seams and moving the surface by at most 1% of its size. Back faces are culled on closed, opaque surfaces even when their material is double-sided. With fewer triangles drawn the shader does matter again: the full studio shader would take the garden gnome from 49 to 35 FPS.

The R36S kernel wakes sleeping threads only on its 4 ms timer tick, so a plain sleep stretched frames to about 24 ms. Frames are paced to a fixed schedule instead: the app sleeps until 4.5 ms before a frame is due and spins the rest.

With these changes, measured at the default render scale while the model turns, the bust, gnome, knight, chess set, pocket watch, tyrannosaurus, flight helmet and V8 engine hold the 49 FPS cap, zoomed in or in wireframe. `MODELSVIEWER_TIMING=1` prints the figures for a run; the GPU's own busy time is in `/proc/PID/fdinfo` after writing 1 to `/sys/bus/platform/drivers/panfrost/*/profiling`.

A new model's textures are uploaded on the drawing thread, which pauses the picture for that frame: about 60 ms for the bust, 220 ms for the flight helmet and 480 ms for the engine's 20 materials. Building every mipmap level on the loader thread instead of with Panfrost's `glGenerateMipmap`, and widening RGB textures to RGBA there, brought the engine's pause down from 700 ms. Most of what remains is uploading each mipmap level. When switching models, the next one is read while the last slides away, and it is uploaded only once the stage is empty and any loading spinner has faded, so the pause falls on a still frame.

## Release

The Store and package icon is an original brass M on a gallery backdrop. Regenerate the committed PNG with `rsvg-convert store/icon.svg -o store/icon.png`.

Pull requests are checked by commenting `/ci`, which gizlet-bot posts when a pull request opens or changes. CI runs `./scripts/dev.sh test` and packages the app on Gizlet OS (ARM64 Linux), Windows and macOS runners, and reports the `CI` check once every platform has packaged.

After the tests and all four `.gzl` builds pass, every push to `main` publishes a GitHub pre-release tagged `v<version>-dev.<run number>` to the Gizlet Store's dev channel. To publish to stable, push the tag `v<version>` on a commit in `main` whose `gizlet.toml` declares that version. Then raise the plain `version` in a pull request. To retry, rerun the latest build on `main` for dev, or run CI on the tag for stable.

## Layout

| Path | Holds |
| --- | --- |
| `gizlet.toml`, `store/` | The app manifest, Store text, icon, cover and screenshots |
| `AGENTS.md` | Rules for coding agents |
| `src/main.rs` | The window, the frame loop and captures |
| `src/app.rs` | The gallery, viewer and about screens and their controls |
| `src/scene.rs` | Reading GLB files: meshes split for 16-bit indices, materials, images, nodes, skins and animations |
| `src/anim.rs` | Sampling clips, cross-fades, world and joint matrices |
| `src/gpu.rs` | Shaders, uploads, the stage, the shadow and the styles, over rlgl |
| `src/text.rs`, `src/ui.rs` | Strings in both languages, rayui text layout and drawing helpers |
| `src/input.rs` | Keyboard, mouse, gamepads and handheld buttons through [gizlet-device-input](https://github.com/gizlet/device-input) |
| `src/catalog.rs`, `src/loader.rs`, `src/settings.rs` | The model catalog, background loading and saved settings |
| `assets/` | The handheld models and their card pictures |
| `tools/models/` | The model asset pipeline |
| `scripts/` | Development, packaging, the zig cross-compiler wrapper and the static MSVC runtime for raylib |
| `.cargo/config.toml` | Static C runtime for Windows builds |

The zig wrapper, the packer and the Windows runtime settings come from [The Little Prince](https://github.com/gizlet/little-prince).

## License

The code is MIT. The models keep their own licenses, CC0 1.0 or CC BY 4.0, listed in [ASSETS.md](ASSETS.md). The packages also include the MIT notices for `rayui` and `gizlet-device-input` and the SIL Open Font License and Apache 2.0 notices for `rayui`'s embedded fallback fonts.

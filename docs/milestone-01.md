# Milestone 1: Cross-Platform wgpu + eframe Skeleton

Part of the RDF visualization tool project. This document is the full spec for milestone 1 and is intended to be handed to an implementer (human or agent) verbatim.

## Goal

A repository that builds and runs an empty "hello graph" window on Linux, macOS, Windows, and in the browser via WebAssembly. No RDF, no graph logic yet — just prove the build/deploy pipeline across all four targets with CI enforcing it.

## Acceptance criteria

A reviewer can, from a clean clone:

1. `cargo run` on Linux, macOS, and Windows and see a native window with an egui side panel and a wgpu-rendered canvas drawing a single colored triangle (or quad) via a custom render pass.
2. `trunk serve` and open `http://localhost:8080` in a WebGPU-capable browser (Chrome/Edge stable, or Firefox Nightly with the flag) and see the same UI.
3. `cargo test` passes.
4. CI runs on push: builds all three native targets and the `wasm32-unknown-unknown` target, runs tests, runs `cargo fmt --check` and `cargo clippy -D warnings`.
5. A `README.md` explains how to run each target and what WebGPU browser support looks like.

## Repository layout

```
rdf-viz/                      (pick your own name)
├── Cargo.toml                (workspace)
├── rust-toolchain.toml       (pin stable, e.g. 1.86+)
├── README.md
├── .github/workflows/ci.yml
├── index.html                (trunk entry for WASM)
├── Trunk.toml
└── crates/
    └── app/
        ├── Cargo.toml
        └── src/
            ├── lib.rs        (shared app logic, eframe::App impl)
            ├── main.rs       (native entry: eframe::run_native)
            ├── wasm.rs       (wasm entry: eframe::WebRunner)
            ├── canvas.rs     (wgpu CallbackTrait impl, render pass)
            └── shaders/
                └── triangle.wgsl
```

A workspace now, even with one crate, so milestone 2+ can add `crates/rdf-core`, `crates/layout`, etc. without restructuring.

## Key dependencies

Pick current stable versions at implementation time; approximate shape:

- `eframe` with features `["wgpu"]` — this is the critical choice. eframe's wgpu backend gives you WebGPU on web and Vulkan/Metal/DX12 native, all from one code path.
- `egui` (comes via eframe)
- `wgpu` — match the version eframe re-exports to avoid two wgpu versions in the graph. Use eframe's re-export (`eframe::wgpu`) rather than declaring your own.
- `bytemuck` with `derive` for vertex/uniform buffer POD types
- `pollster` for native async-to-sync on the wgpu init
- `log` + `env_logger` (native) / `console_log` + `console_error_panic_hook` (wasm)
- `wasm-bindgen`, `web-sys`, `wasm-bindgen-futures` for the wasm entry point

## Entry points

**Native (`main.rs`):** standard `eframe::run_native` with `NativeOptions { renderer: eframe::Renderer::Wgpu, .. }`.

**Web (`wasm.rs`):** `#[wasm_bindgen(start)]` function that installs the panic hook, initializes `console_log`, gets the `<canvas>` element by id, and calls `eframe::WebRunner::new().start(canvas, web_options, Box::new(|cc| Ok(Box::new(App::new(cc)))))`.

**`index.html`:** a minimal page with `<canvas id="the_canvas_id">` and the trunk `<link data-trunk rel="rust" />` directive. Set `--target web` in `Trunk.toml`.

## The custom wgpu render pass

This is the part that proves WebGPU actually works, not just egui. Inside `canvas.rs`:

1. Implement `egui_wgpu::CallbackTrait` on a `TriangleCallback` struct.
2. In `prepare`, lazily create (and cache in `CallbackResources`) a render pipeline compiled from `triangle.wgsl`, plus a vertex buffer with three vertices.
3. In `paint`, issue a single draw call.
4. In `lib.rs`'s `eframe::App::update`, allocate a rect in a `CentralPanel`, then `ui.painter().add(egui_wgpu::Callback::new_paint_callback(rect, TriangleCallback))`.
5. Also add a `SidePanel::left` with a label like "Filters (coming soon)" so the UI shell is visible from day one.

The WGSL shader is trivial — hardcoded positions via `@builtin(vertex_index)`, a solid color output. No vertex buffer needed if you want to keep it to ~15 lines; but do wire up a real vertex buffer so milestone 2 inherits the pattern.

## Trunk config

`Trunk.toml`:

```toml
[build]
target = "index.html"

[serve]
address = "127.0.0.1"
port = 8080
```

`index.html` should include the canvas and a short note about WebGPU availability so users who land on it in Safari know why it's blank.

## CI (`.github/workflows/ci.yml`)

Matrix across `ubuntu-latest`, `macos-latest`, `windows-latest`:

- `cargo fmt --all -- --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --all`
- `cargo build --release`

Separate `wasm` job on `ubuntu-latest`:

- install `wasm32-unknown-unknown` target
- install `trunk` (via `cargo binstall trunk` or the install-action)
- `trunk build --release`

Cache `~/.cargo` and `target/` per standard `Swatinem/rust-cache` action.

## README requirements

Must cover:

- Prerequisites (Rust stable, `trunk` for web)
- `cargo run` for native
- `trunk serve --open` for web
- WebGPU browser support table (Chrome/Edge stable yes, Firefox stable yes as of 2025, Safari 26+)
- How to enable verbose wgpu logging (`RUST_LOG=wgpu_core=warn,wgpu_hal=warn`)

## Explicit non-goals for milestone 1

Spell these out so no scope creep happens:

- No RDF parsing, no oxigraph dependency yet
- No graph data structures
- No text rendering via glyphon
- No picking, no camera controls
- No force simulation
- No animated textures
- WebGL2 fallback is out of scope — WebGPU only

## Suggested implementation order

Work in small commits and verify each step runs before moving on:

1. Workspace skeleton + `crates/app` + native hello-world eframe app (no custom wgpu yet). Confirm `cargo run` opens a window.
2. Add the custom wgpu render pass (triangle via `CallbackTrait`). Confirm the triangle draws inside the central panel.
3. Add the WASM entry point, `index.html`, and `Trunk.toml`. Confirm `trunk serve` shows the same UI in a WebGPU-capable browser.
4. Add CI workflow. Confirm all matrix jobs pass.
5. Write the README.

## Handoff prompt for Claude Code

> Read `docs/milestone-01.md`. This is the full spec for the first milestone of an RDF visualization tool. Implement it end to end. Work in small commits — start with the workspace skeleton and a native hello-world eframe app, get that running, then add the custom wgpu triangle render pass, then the WASM target, then CI. After each step, run the relevant build/test commands to confirm it works before moving on. Ask me before making design choices that aren't specified in the doc. When you hit the WebGPU browser-support question in the README, ask me which browsers we're targeting as the minimum.

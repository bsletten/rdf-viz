# rdf-viz

Cross-platform RDF visualization tool — loads a Turtle/N-Triples/N-Quads
file, builds a graph from its triples, and renders nodes and edges on
GPU via `wgpu` inside an `eframe` UI. Runs on Linux, macOS, Windows, and
in the browser via WebAssembly (WebGPU).

Current status: milestone 2. Nodes and edges render as instanced GPU
primitives with a pan/zoom 2D camera. Force-directed layout, labels,
and filtering are still to come in later milestones.

## Prerequisites

- [Rust stable](https://rustup.rs/) (the project pins `1.92` via
  `rust-toolchain.toml`)
- [`trunk`](https://trunkrs.dev/) for the web target:
  `cargo install --locked trunk` (or `cargo binstall trunk`)
- Linux only: the usual egui/X11/Wayland dev headers
  (`libxkbcommon-dev`, `libxcb-*-dev`, `libgtk-3-dev`)

## Run natively

```sh
cargo run
```

Opens a window with a left side panel ("RDF Viz") and a central
`wgpu`-rendered canvas. Backend is Vulkan on Linux, Metal on macOS,
DX12 on Windows.

Click **Load sample** to load the bundled FOAF graph in
`examples/foaf-sample.ttl`, or **Load file** to pick an RDF file
(`.ttl`, `.nt`, `.nq`) from disk.

### Controls

- **Left-drag** — pan the view.
- **Mouse wheel** — zoom toward the cursor.
- No keyboard shortcuts yet.

For verbose wgpu logs:

```sh
RUST_LOG=info,wgpu_core=warn,wgpu_hal=warn cargo run
```

## Run in the browser

```sh
trunk serve --open
```

This serves the app on <http://localhost:8080>. Click **Load sample**
to see the bundled FOAF graph, **Load file** to open a file picker, or
drag an RDF file onto the canvas. If WebGPU is unavailable in your
browser, the page shows a short explanation instead of the canvas.

To produce a static release bundle under `dist/`:

```sh
trunk build --release
```

## WebGPU browser support

This project targets WebGPU only. There is no WebGL2 fallback.

| Browser            | Status                                    |
|--------------------|-------------------------------------------|
| Chrome 113+        | Supported on Windows, macOS, ChromeOS     |
| Edge 113+          | Supported on Windows, macOS               |
| Firefox stable     | Supported on Windows (141+, shipped 2025) |
| Firefox Nightly    | Supported on Linux and macOS behind flag  |
| Safari 26+         | Supported on macOS and iOS                |
| Safari ≤ 18        | Not supported                             |

See [caniuse.com/webgpu](https://caniuse.com/webgpu) for the
authoritative current matrix.

## Layout

```
rdf-viz/
├── Cargo.toml              (workspace)
├── rust-toolchain.toml
├── Trunk.toml
├── index.html              (trunk entry for the WASM target)
├── .github/workflows/ci.yml
├── examples/
│   └── foaf-sample.ttl     (bundled demo graph)
└── crates/
    ├── app/                (eframe UI, input, file loading, glue)
    │   └── src/
    │       ├── lib.rs          (eframe::App impl + camera input)
    │       ├── main.rs         (native entry)
    │       ├── wasm.rs         (wasm entry, wasm-bindgen start)
    │       ├── wasm_load.rs    (web file input + drag-drop)
    │       ├── scene.rs        (egui_wgpu::CallbackTrait)
    │       └── graph_view.rs   (layout + instance builders)
    ├── rdf-core/           (Graph data model + oxrdfio loader)
    │   └── src/
    │       ├── graph.rs
    │       ├── loader.rs
    │       └── lib.rs
    └── render/             (wgpu pipelines, no egui)
        └── src/
            ├── camera.rs
            ├── nodes.rs
            ├── edges.rs
            ├── lib.rs
            └── shaders/
                ├── node.wgsl
                └── edge.wgsl
```

`rdf-core` parses RDF via `oxrdf` + `oxrdfio` and folds triples into a
`Graph` with interned `NodeId`s. `render` owns wgpu pipelines (2D camera,
instanced node and edge draws). `app` is the only crate that depends on
both, wires them into an eframe callback, and handles input.

## CI

`.github/workflows/ci.yml` runs on every push and pull request:

- Matrix of `ubuntu-latest`, `macos-latest`, `windows-latest` for
  `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --all`,
  and `cargo build --release`.
- A separate `wasm` job that clippy-checks `wasm32-unknown-unknown`
  and runs `trunk build --release`.

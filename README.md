# rdf-viz

Cross-platform RDF visualization tool. This is milestone 1 — an empty
"hello graph" shell that renders an egui side panel plus a `wgpu`-drawn
triangle inside a central canvas, on Linux, macOS, Windows, and the web
(WebGPU).

No RDF, no graph logic, no layout yet. The goal of this milestone is to
prove the four-target build and deploy pipeline.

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

Opens a window with a left side panel ("Filters (coming soon)") and a
central canvas drawing a single colored triangle through a custom wgpu
render pass. Backend is Vulkan on Linux, Metal on macOS, DX12 on Windows.

For verbose wgpu logs:

```sh
RUST_LOG=info,wgpu_core=warn,wgpu_hal=warn cargo run
```

## Run in the browser

```sh
trunk serve --open
```

This serves the app on <http://localhost:8080>. Open it in a
WebGPU-capable browser (see below). If WebGPU is unavailable in your
browser, the page shows a short explanation instead of the canvas.

To produce a static release bundle under `dist/`:

```sh
trunk build --release
```

## WebGPU browser support

This project targets WebGPU only. There is no WebGL2 fallback in
milestone 1.

| Browser            | Status                                    |
|--------------------|-------------------------------------------|
| Chrome 113+        | Supported on Windows, macOS, ChromeOS     |
| Edge 113+          | Supported on Windows, macOS               |
| Firefox stable     | Supported on Windows (141+, shipped 2025) |
| Firefox Nightly    | Supported on Linux and macOS behind flag  |
| Safari 26+         | Supported on macOS and iOS                |
| Safari ≤ 18        | Not supported                             |
| Any browser, Linux | Chrome/Edge stable works; Firefox Nightly |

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
└── crates/
    └── app/
        ├── Cargo.toml
        └── src/
            ├── lib.rs      (shared eframe::App impl)
            ├── main.rs     (native entry)
            ├── wasm.rs     (wasm entry, wasm-bindgen start)
            ├── canvas.rs   (egui_wgpu::CallbackTrait render pass)
            └── shaders/
                └── triangle.wgsl
```

The workspace has one crate today; `crates/rdf-core`, `crates/layout`,
etc. will live next to `app` in later milestones.

## CI

`.github/workflows/ci.yml` runs on every push and pull request:

- Matrix of `ubuntu-latest`, `macos-latest`, `windows-latest` for
  `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --all`,
  and `cargo build --release`.
- A separate `wasm` job that clippy-checks `wasm32-unknown-unknown`
  and runs `trunk build --release`.

# Milestone 2: RDF Core + First Real Node Rendering

Part of the RDF visualization tool project. Builds on milestone 1 (the cross-platform eframe + wgpu skeleton). This document is the full spec for milestone 2 and is intended to be handed to an implementer (human or agent) verbatim.

## Goal

Load an RDF file, turn its triples into a graph data model, lay the nodes out with simple random or circular positions, and render them as instanced quads via wgpu — still on all four targets (Linux, macOS, Windows, WASM). No force simulation yet, no labels yet, no filtering yet. The deliverable proves that the RDF → graph → GPU pipeline works end to end.

## Acceptance criteria

A reviewer can, from the milestone 1 baseline:

1. Launch the app (native or web) and see a "Load RDF" button in the left side panel.
2. On native: click it and pick a `.ttl`, `.nt`, or `.nq` file from disk. On web: drag-and-drop an RDF file onto the canvas, or use a file input.
3. The app parses the file via oxigraph, converts triples to a graph (nodes = subjects/objects, edges = predicates), and renders every node as a colored instanced quad at a deterministic position in the central panel.
4. Edges are rendered as thin line segments between connected nodes.
5. A status line in the side panel shows counts: `N triples · M nodes · E edges`.
6. Mouse wheel zooms the view; click-and-drag pans. The camera state is a simple 2D transform (pan + zoom), no rotation.
7. Ship a small sample `.ttl` file in `examples/` (e.g., a FOAF snippet with ~20 people) and a "Load sample" button that loads it without touching the filesystem — this is what makes the WASM demo work out of the box.
8. `cargo test` passes, including unit tests on the RDF → graph conversion.
9. CI still green on all targets.

## Repository additions

```
rdf-viz/
├── crates/
│   ├── app/                  (existing)
│   ├── rdf-core/             (NEW)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── graph.rs      (Node, Edge, Graph types)
│   │       └── loader.rs     (oxigraph parse → Graph)
│   └── render/               (NEW)
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs
│           ├── camera.rs     (2D pan/zoom uniform)
│           ├── nodes.rs      (instanced node pipeline)
│           ├── edges.rs      (instanced edge pipeline)
│           └── shaders/
│               ├── node.wgsl
│               └── edge.wgsl
├── examples/
│   └── foaf-sample.ttl       (NEW)
```

The workspace gets two new crates so the RDF logic and the rendering logic can be tested and reused independently. `crates/app` depends on both and wires them together.

## Data model

In `rdf-core/src/graph.rs`:

```rust
pub type NodeId = u32;

pub struct Node {
    pub id: NodeId,
    pub term: NodeTerm,      // IRI, BlankNode, or Literal
}

pub enum NodeTerm {
    Named(String),           // IRI as string
    Blank(String),
    Literal { value: String, datatype: Option<String>, language: Option<String> },
}

pub struct Edge {
    pub source: NodeId,
    pub target: NodeId,
    pub predicate: String,   // IRI
}

pub struct Graph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    // Lookup so re-seeing the same term reuses a NodeId
    // (not serialized, rebuilt on load)
}
```

Notes:

- One `NodeId` per unique RDF term. A term that appears as both subject and object gets one node. Literals get their own nodes (separate from IRIs with the same lexical form).
- `NodeId` is a `u32` so it fits in an instance buffer and leaves room for a "null" sentinel later.
- Store predicate as a string for now; interning comes later when filtering needs it.
- Don't store positions in `Node`. Layout is a separate concern — keep positions in a parallel `Vec<[f32; 2]>` owned by the app or a layout module. This milestone just initializes them (see "Layout" below).

## RDF loading

In `rdf-core/src/loader.rs`, expose:

```rust
pub fn load_from_bytes(bytes: &[u8], format: RdfFormat) -> Result<Graph, LoadError>;
pub fn load_from_str(text: &str, format: RdfFormat) -> Result<Graph, LoadError>;
```

Use oxigraph's `oxrdfio` (or whatever the current reader API is — check at implementation time) to parse. Accept at minimum: Turtle, N-Triples, N-Quads. Named graphs in N-Quads are parsed but not surfaced in the UI yet; just log that they were seen.

Unit tests in `rdf-core`:

- Parse a 3-triple Turtle string, assert node and edge counts.
- Parse a triple where the same IRI is subject and object; assert only one node is created.
- Parse a triple with a literal object; assert the literal is its own node with the correct `NodeTerm::Literal` variant.
- Parse invalid RDF; assert a `LoadError` is returned (not a panic).

## Layout (placeholder)

Not a real layout engine yet. In `crates/app`, after loading a graph, assign positions with a simple deterministic scheme — either:

- Circular: evenly space nodes on a circle of radius proportional to `sqrt(node_count)`.
- Grid: lay nodes out on a square grid.

Either is fine. Keep it in `app` (not `render`) in a ~20-line function; milestone 3 replaces it with force-directed layout.

## Rendering

### Camera (`render/src/camera.rs`)

A 2D camera with pan (x, y offset in world space) and zoom (scalar). Produces a `view_proj: mat4x4<f32>` uniform suitable for WGSL. Write a small `Camera` struct and a `CameraUniform` POD (bytemuck) for GPU upload.

Basic input handling lives in `crates/app`:

- Mouse wheel → zoom toward cursor.
- Left-button drag → pan.
- No keyboard controls required for this milestone.

### Node pipeline (`render/src/nodes.rs`, `shaders/node.wgsl`)

- Vertex buffer: a single unit quad (4 vertices, indexed with 6 indices, or triangle-strip with 4).
- Instance buffer: `Vec<NodeInstance>` where each instance is `{ position: [f32; 2], radius: f32, color: [f32; 4] }`.
- Vertex shader expands the quad by `radius` around `position`, transforms by the camera's `view_proj`.
- Fragment shader draws a filled circle by discarding fragments where `length(local_pos) > 1.0`. (Anti-aliased edge via `smoothstep` around the boundary.)
- Color: for now, hash the node's term string to a hue; literals one color, IRIs another. This lets the user see structure without a legend.

### Edge pipeline (`render/src/edges.rs`, `shaders/edge.wgsl`)

- Instanced line rendering. Easiest approach: a unit quad per edge, expanded in the vertex shader to a thin rectangle between `source_pos` and `target_pos` with a fixed pixel width.
- Instance buffer: `Vec<EdgeInstance>` where each is `{ source: [f32; 2], target: [f32; 2], color: [f32; 4] }`.
- No arrowheads yet (milestone 4+). Edges are undirected visually even though the underlying triple is directed — keep a TODO in the code.

### Integration

The app's `eframe::App::update` creates a `CentralPanel`, allocates its full rect, and adds a `Callback` that runs the edge pipeline then the node pipeline (edges behind nodes). The callback's `CallbackResources` caches pipelines across frames — do not recreate them per frame.

Instance buffers: for this milestone, rebuild both instance buffers whenever the graph changes. No incremental updates yet.

## UI additions (egui side panel)

Left side panel should contain:

- Heading: "RDF Viz"
- A **Load file** button (native: opens file dialog via `rfd`; web: triggers a hidden `<input type="file">` via `web-sys`).
- A **Load sample** button that calls `load_from_str(include_str!("../../examples/foaf-sample.ttl"), RdfFormat::Turtle)`.
- Status line: `{triples} triples · {nodes} nodes · {edges} edges` (or "No graph loaded").
- Placeholder section: "Filters (coming in milestone 3)".

On the web, drag-and-drop onto the canvas should also trigger a load. Detect format from file extension; fall back to Turtle.

## Sample data

`examples/foaf-sample.ttl` — a small FOAF graph with maybe 15–25 entities and a mix of IRI and literal objects. Nothing fancy; the purpose is to give someone opening the web build something to click. A few interconnected `foaf:Person` nodes with `foaf:knows` edges and some literal names/ages is enough.

## Dependencies added

- `oxigraph` (or just `oxrdf` + `oxrdfio` if you want a smaller footprint — check which is WASM-friendly at implementation time; oxigraph's storage backends aren't needed for parsing).
- `rfd` for native file dialogs (with the `xdg-portal` feature on Linux).
- `bytemuck` already present from milestone 1.
- No new web-side deps beyond what `web-sys` already gives you for file input and drag-drop events.

Verify every new crate compiles to `wasm32-unknown-unknown`. This is the most likely failure mode — some Rust libraries pull in `mio` or raw filesystem calls that break WASM builds. oxigraph-the-store does; `oxrdf` + `oxrdfio` alone should not.

## Performance targets

Not a serious focus yet, but sanity checks:

- 1,000-node / 5,000-edge graph should render at 60fps on a mid-range laptop.
- File load + graph construction for the same size should complete in under 500ms.

If you blow these targets by 10x, stop and investigate before moving on — it probably means instance buffers are being rebuilt every frame or pipelines are being recompiled.

## Explicit non-goals for milestone 2

- No force-directed layout (milestone 3).
- No labels / text rendering (milestone 4).
- No class or graph filters (milestone 3 or 4).
- No picking / hit-testing (milestone 5).
- No property inspector panel (milestone 5).
- No animated textures (later milestone).
- No arrowheads or edge styling by predicate (later).
- No SPARQL queries from the UI (later).
- No persistence of loaded graphs between sessions.

## Suggested implementation order

Commit after each step and verify it builds on at least native before moving on:

1. Add the `rdf-core` crate with `Graph`, `Node`, `Edge`, `NodeTerm` types and their tests. No oxigraph yet — hand-construct graphs in tests.
2. Add the oxigraph-based loader. Write parsing tests. Verify the crate still builds to `wasm32-unknown-unknown`.
3. Add the `render` crate skeleton with the `Camera` type and a node pipeline that draws a hard-coded array of 10 nodes at fixed positions. Swap it into `app`, replacing the milestone-1 triangle.
4. Add the edge pipeline. Render a few hard-coded edges.
5. Wire `rdf-core` + `render` together in `app`: load-sample button → graph → positions → instance buffers → draw. Status line updates.
6. Add camera input handling (wheel zoom, drag pan).
7. Add native file dialog via `rfd`, then web file input + drag-drop.
8. Write `examples/foaf-sample.ttl`. Confirm the sample button works on both native and web.
9. Update README with screenshots and the new controls.
10. Verify CI passes on all targets.

## Handoff prompt for Claude Code

> Read `docs/milestone-02.md`. This is the full spec for the second milestone of the RDF visualization tool. Milestone 1 is already merged — the `crates/app` skeleton with eframe + wgpu + trunk is in place. Implement milestone 2 end to end. Work in small commits following the suggested implementation order. After each step, run the relevant build/test commands on native to confirm it works before moving on; verify WASM builds at steps 2, 5, and 9 at minimum. Ask me before making design choices that aren't specified in the doc — in particular, ask before picking between `oxigraph` and `oxrdf` + `oxrdfio` once you've checked which compiles cleanly to WASM. Do not start on force-directed layout, labels, or filters — those are explicitly deferred to later milestones.

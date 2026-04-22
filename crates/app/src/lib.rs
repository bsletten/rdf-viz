mod graph_view;
mod scene;

#[cfg(target_arch = "wasm32")]
pub mod wasm;

use eframe::egui_wgpu;
use rdf_core::{Graph, RdfFormat};
use render::{Camera, EdgeInstance, NodeInstance};
use scene::{SceneCallback, SceneState};

const FOAF_SAMPLE: &str = include_str!("../../../examples/foaf-sample.ttl");

/// Zoom factor per wheel unit — tuned to feel roughly 1.25× per "notch".
const WHEEL_ZOOM_SENSITIVITY: f32 = 0.002;
const MIN_ZOOM: f32 = 0.05;
const MAX_ZOOM: f32 = 50.0;

pub struct App {
    camera: Camera,
    loaded: Option<LoadedGraph>,
    last_error: Option<String>,
}

struct LoadedGraph {
    graph: Graph,
    node_instances: Vec<NodeInstance>,
    edge_instances: Vec<EdgeInstance>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        if let Some(render_state) = &cc.wgpu_render_state {
            scene::install(render_state);
        } else {
            log::error!("wgpu render state unavailable — did you enable the wgpu renderer?");
        }
        Self {
            camera: Camera::default(),
            loaded: None,
            last_error: None,
        }
    }

    fn load_from_str(&mut self, text: &str, format: RdfFormat) {
        match rdf_core::load_from_str(text, format) {
            Ok(graph) => {
                let positions = graph_view::layout_circle(graph.node_count());
                let node_instances = graph_view::build_node_instances(&graph, &positions);
                let edge_instances = graph_view::build_edge_instances(&graph, &positions);
                self.loaded = Some(LoadedGraph {
                    graph,
                    node_instances,
                    edge_instances,
                });
                self.last_error = None;
            }
            Err(err) => {
                log::error!("rdf load failed: {err}");
                self.last_error = Some(err.to_string());
            }
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::left("filters")
            .resizable(true)
            .default_size(260.0)
            .show_inside(ui, |ui| {
                ui.heading("RDF Viz");
                ui.separator();

                if ui.button("Load sample").clicked() {
                    self.load_from_str(FOAF_SAMPLE, RdfFormat::Turtle);
                }

                ui.separator();

                if let Some(lg) = &self.loaded {
                    let triples = lg.graph.edges.len();
                    let nodes = lg.graph.nodes.len();
                    let edges = lg.graph.edges.len();
                    ui.label(format!("{triples} triples · {nodes} nodes · {edges} edges"));
                } else {
                    ui.label("No graph loaded");
                }

                if let Some(err) = &self.last_error {
                    ui.colored_label(
                        egui::Color32::from_rgb(210, 90, 90),
                        format!("load error: {err}"),
                    );
                }

                ui.separator();
                ui.label("Filters (coming in milestone 3)");
            });

        egui::CentralPanel::default().show_inside(ui, |ui| {
            let available = ui.available_size();
            let (rect, response) = ui.allocate_exact_size(available, egui::Sense::drag());

            self.handle_camera_input(ui, &response, rect);

            let viewport_px = [rect.width().max(1.0), rect.height().max(1.0)];
            let (nodes, edges) = self
                .loaded
                .as_ref()
                .map(|lg| (lg.node_instances.clone(), lg.edge_instances.clone()))
                .unwrap_or_default();
            let state = SceneState {
                camera: self.camera,
                viewport_px,
                nodes,
                edges,
            };
            ui.painter().add(egui_wgpu::Callback::new_paint_callback(
                rect,
                SceneCallback { state },
            ));
        });
    }

    #[cfg(target_arch = "wasm32")]
    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(&mut *self)
    }
}

impl App {
    fn handle_camera_input(&mut self, ui: &egui::Ui, response: &egui::Response, rect: egui::Rect) {
        // Left-drag → pan. drag_delta is in egui points, so we divide by zoom
        // to translate into world units (the camera uniform is also in points).
        if response.dragged_by(egui::PointerButton::Primary) {
            let delta = response.drag_delta();
            self.camera.pan[0] -= delta.x / self.camera.zoom;
            self.camera.pan[1] -= delta.y / self.camera.zoom;
        }

        // Wheel → zoom toward the cursor. Only engage while the pointer is over
        // this rect so side-panel scroll doesn't steal zoom.
        if !response.hovered() {
            return;
        }
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll == 0.0 {
            return;
        }
        let Some(pointer) = ui.input(|i| i.pointer.hover_pos()) else {
            return;
        };
        let local = [pointer.x - rect.min.x, pointer.y - rect.min.y];
        let viewport_px = [rect.width().max(1.0), rect.height().max(1.0)];

        let before = self.camera.screen_to_world(local, viewport_px);
        let factor = (scroll * WHEEL_ZOOM_SENSITIVITY).exp();
        self.camera.zoom = (self.camera.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        let after = self.camera.screen_to_world(local, viewport_px);

        self.camera.pan[0] += before[0] - after[0];
        self.camera.pan[1] += before[1] - after[1];
    }
}

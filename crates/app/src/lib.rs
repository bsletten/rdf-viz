mod scene;

#[cfg(target_arch = "wasm32")]
pub mod wasm;

use eframe::egui_wgpu;
use render::{Camera, EdgeInstance, NodeInstance};
use scene::{SceneCallback, SceneState};

pub struct App {
    camera: Camera,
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
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::left("filters")
            .resizable(true)
            .default_size(240.0)
            .show_inside(ui, |ui| {
                ui.heading("RDF Viz");
                ui.separator();
                ui.label("No graph loaded");
                ui.separator();
                ui.label("Filters (coming in milestone 3)");
            });

        egui::CentralPanel::default().show_inside(ui, |ui| {
            let available = ui.available_size();
            let (rect, _response) = ui.allocate_exact_size(available, egui::Sense::hover());

            let viewport_px = [rect.width().max(1.0), rect.height().max(1.0)];
            let (nodes, edges) = demo_scene();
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

/// A placeholder ring of 10 nodes with chained edges. Replaced once milestone-2
/// wires in a real graph.
fn demo_scene() -> (Vec<NodeInstance>, Vec<EdgeInstance>) {
    const COUNT: usize = 10;
    const RING_RADIUS: f32 = 200.0;
    const NODE_R: f32 = 20.0;

    let positions: Vec<[f32; 2]> = (0..COUNT)
        .map(|i| {
            let theta = i as f32 / COUNT as f32 * std::f32::consts::TAU;
            [theta.cos() * RING_RADIUS, theta.sin() * RING_RADIUS]
        })
        .collect();

    let nodes: Vec<NodeInstance> = positions
        .iter()
        .enumerate()
        .map(|(i, &position)| {
            let hue = i as f32 / COUNT as f32;
            let (r, g, b) = hsv_to_rgb(hue, 0.7, 0.95);
            NodeInstance {
                position,
                radius: NODE_R,
                color: [r, g, b, 1.0],
            }
        })
        .collect();

    let edges: Vec<EdgeInstance> = (0..COUNT)
        .map(|i| EdgeInstance {
            source: positions[i],
            target: positions[(i + 1) % COUNT],
            color: [0.6, 0.6, 0.6, 0.8],
        })
        .collect();

    (nodes, edges)
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let i = (h * 6.0).floor();
    let f = h * 6.0 - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    match i as i32 % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    }
}

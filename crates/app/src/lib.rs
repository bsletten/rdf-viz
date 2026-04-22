mod canvas;

#[cfg(target_arch = "wasm32")]
pub mod wasm;

use eframe::egui_wgpu;

pub struct App;

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        if let Some(render_state) = &cc.wgpu_render_state {
            canvas::install(render_state);
        } else {
            log::error!("wgpu render state unavailable — did you enable the wgpu renderer?");
        }
        Self
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::left("filters")
            .resizable(true)
            .default_size(220.0)
            .show_inside(ui, |ui| {
                ui.heading("rdf-viz");
                ui.separator();
                ui.label("Filters (coming soon)");
            });

        egui::CentralPanel::default().show_inside(ui, |ui| {
            let available = ui.available_size();
            let (rect, _response) = ui.allocate_exact_size(available, egui::Sense::hover());
            ui.painter().add(egui_wgpu::Callback::new_paint_callback(
                rect,
                canvas::TriangleCallback,
            ));
        });
    }

    #[cfg(target_arch = "wasm32")]
    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(&mut *self)
    }
}

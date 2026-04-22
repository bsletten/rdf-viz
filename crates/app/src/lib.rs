pub struct App;

impl App {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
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
            ui.label("(hello graph placeholder)");
        });
    }
}

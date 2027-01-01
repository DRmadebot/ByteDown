use eframe::egui;

// Everything the window needs to remember goes in here. Nothing yet.
#[derive(Default)]
struct ByteDownApp {}

impl eframe::App for ByteDownApp {
    // egui calls this every time it redraws the window.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("ByteDown");
        });
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "ByteDown",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(ByteDownApp::default()))),
    )
}
use crate::main_page_drawer_host::state::MainPageDrawerHostState;
use crate::main_page_drawer_host::ui::draw;

#[test]
fn main_page_drawer_host_ui_draw_executes_without_panicking() {
    let state = MainPageDrawerHostState::default();
    let context = egui::Context::default();
    let output = context.run_ui(egui::RawInput::default(), |root| {
        egui::CentralPanel::default().show(root, |ui| {
            let _ = draw(ui, &state);
        });
    });
    output.drop_without_applying_deltas();
}

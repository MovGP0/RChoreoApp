#[test]
fn splash_screen_host_ui_draws_without_panicking() {
    let state = super::splash_screen_host::ui::SplashScreenUiState::default();
    let context = egui::Context::default();

    let output = context.run_ui(egui::RawInput::default(), |root| {
        egui::CentralPanel::default().show(root, |ui| {
            super::splash_screen_host::ui::draw(ui, &state);
        });
    });
    output.drop_without_applying_deltas();
}

#[test]
fn splash_screen_host_handles_empty_image_path() {
    let state = super::splash_screen_host::ui::SplashScreenUiState {
        splash_image_path: String::new(),
    };
    let context = egui::Context::default();

    let output = context.run_ui(egui::RawInput::default(), |root| {
        egui::CentralPanel::default().show(root, |ui| {
            super::splash_screen_host::ui::draw(ui, &state);
        });
    });
    output.drop_without_applying_deltas();
}

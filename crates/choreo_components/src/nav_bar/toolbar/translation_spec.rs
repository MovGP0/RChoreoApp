use super::{InteractionMode, Picker, choices};
use crate::material::styling::material_palette::{MaterialTheme, with_current_material_palette};
use crate::nav_bar::state::MODE_OPTIONS;
use crate::nav_bar::translations::{mode_text, nav_bar_translations};

#[test]
fn popup_labels_are_rendered_in_each_supported_language() {
    // Arrange
    let ctx = egui::Context::default();
    let palette = MaterialTheme::light();
    let mut missing = Vec::new();
    for &locale in choreo_i18n::locales() {
        let strings = nav_bar_translations(locale);
        let mut modes = vec![strings.mode_label.as_str()];
        modes.extend(MODE_OPTIONS.map(|mode| mode_text(&strings, mode)));
        for (kind, expected) in [
            (Picker::Mode, modes),
            (
                Picker::Open,
                vec![
                    &strings.open_label,
                    &strings.choreography,
                    &strings.archive,
                    &strings.music,
                    &strings.floor_plan,
                ],
            ),
            (
                Picker::Save,
                vec![
                    &strings.save_label,
                    &strings.save_as,
                    &strings.choreography,
                    &strings.archive,
                    "show.zip",
                ],
            ),
        ] {
            // Act
            let output = ctx.run_ui(egui::RawInput::default(), |ui| {
                with_current_material_palette(palette, || {
                    choices(ui, kind, &strings, InteractionMode::View, Some("show.zip"));
                });
            });
            for label in expected {
                if !output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.text()==label)) {
                    missing.push(format!("{locale} {label}"));
                }
            }
            output.drop_without_applying_deltas();
        }
    }
    // Assert
    assert!(missing.is_empty(), "Missing popup text {missing:?}");
}

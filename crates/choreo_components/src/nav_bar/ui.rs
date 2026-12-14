use egui::Layout;
use egui::Ui;
use egui::vec2;

use crate::material::components;
use crate::material::styling::material_typography::TypographyRole;

use super::actions::NavBarAction;
use super::hamburger_toggle_button;
use super::state::InteractionMode;
use super::state::NavBarState;
use super::toolbar;
use super::toolbar::Action;
use super::translations::mode_text;
use super::translations::nav_bar_translations;

const MODE_SELECTOR_WIDTH_PX: f32 = 48.0;
const MODE_SELECTOR_HEIGHT_PX: f32 = 48.0;

#[must_use]
pub fn nav_button(state: &NavBarState) -> (&'static str, NavBarAction) {
    if state.is_nav_open {
        ("close_navigation", NavBarAction::CloseNavigation)
    } else {
        ("open_navigation", NavBarAction::ToggleNavigation)
    }
}

#[must_use]
pub fn settings_button(state: &NavBarState) -> (&'static str, NavBarAction) {
    if state.is_choreography_settings_open {
        ("close_settings", NavBarAction::CloseChoreographySettings)
    } else {
        ("open_settings", NavBarAction::ToggleChoreographySettings)
    }
}

#[must_use]
pub fn mode_label(mode: InteractionMode) -> &'static str {
    match mode {
        InteractionMode::View => "ModeView",
        InteractionMode::Move => "ModeMove",
        InteractionMode::RotateAroundCenter => "ModeRotateAroundCenter",
        InteractionMode::RotateAroundDancer => "ModeRotateAroundDancer",
        InteractionMode::Scale => "ModeScale",
        InteractionMode::BodyOrientation => "ModeBodyOrientation",
        InteractionMode::HeadPosition => "ModeHeadPosition",
        InteractionMode::MovementSpline => "ModeMovementSpline",
    }
}

#[must_use]
pub const fn mode_label_role() -> TypographyRole {
    TypographyRole::LabelLarge
}

#[must_use]
pub const fn mode_selector_width_token() -> f32 {
    MODE_SELECTOR_WIDTH_PX
}

#[must_use]
pub const fn mode_selector_height_token() -> f32 {
    MODE_SELECTOR_HEIGHT_PX
}

#[must_use]
pub fn action_button_tokens(state: &NavBarState) -> [&'static str; 6] {
    let nav_token = if state.is_nav_open { "close" } else { "menu" };
    [
        nav_token,
        crate::material::icons::asset_icon_by_key(toolbar::mode_icon(state.selected_mode)).name,
        "settings",
        "fit_to_screen",
        "save",
        "folder_open",
    ]
}

#[must_use]
pub const fn top_bar_action_count() -> usize {
    6
}

#[must_use]
pub fn mode_option_labels(
    strings: &super::translations::NavBarTranslations,
) -> [&str; super::state::MODE_OPTIONS.len()] {
    super::state::MODE_OPTIONS.map(|mode| mode_text(strings, mode))
}

#[must_use]
pub fn settings_button_checked(state: &NavBarState) -> bool {
    state.is_choreography_settings_open
}

#[must_use]
pub fn image_button_checked(state: &NavBarState) -> bool {
    state.is_floor_svg_overlay_open
}

pub fn draw(ui: &mut Ui, state: &NavBarState) -> Vec<NavBarAction> {
    let locale = crate::i18n::locale();
    let strings = nav_bar_translations(locale);
    let mut actions: Vec<NavBarAction> = Vec::new();
    let compact = ui.available_width() < 384.;
    ui.spacing_mut().item_spacing = if compact {
        egui::Vec2::ZERO
    } else {
        vec2(12.0, 12.0)
    };
    ui.with_layout(Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_height(MODE_SELECTOR_HEIGHT_PX);
        if !compact {
            ui.add_space(12.0);
        }
        let nav_response = hamburger_toggle_button::draw(
            ui,
            state.is_nav_open,
            true,
            strings.toggle_navigation_tooltip.as_str(),
            Some(vec2(48.0, 48.0)),
        );
        if nav_response.clicked() {
            let (_, nav_action) = nav_button(state);
            actions.push(nav_action);
        }

        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if !compact {
                ui.add_space(12.0);
            }

            if let Some(action) = toolbar::draw(
                ui,
                &strings,
                state.selected_mode,
                state.is_mode_selection_enabled,
                settings_button_checked(state),
                None,
            ) {
                actions.push(match action {
                    Action::OpenArchive => NavBarAction::OpenArchive,
                    Action::Save => NavBarAction::SaveCurrent,
                    Action::SaveAs(format) => NavBarAction::SaveAs(format),
                    Action::OpenChoreo => NavBarAction::OpenChoreo,
                    Action::OpenMusic => NavBarAction::OpenAudio,
                    Action::OpenFloor => NavBarAction::OpenImage,
                    Action::Reset => NavBarAction::ResetFloorViewport,
                    Action::Settings => settings_button(state).1,
                    Action::Mode(mode) => NavBarAction::SetSelectedMode { mode },
                });
            }
        });
    });

    actions
}

#[must_use]
pub const fn action_button_icon_uris() -> [&'static str; 4] {
    [
        components::icon_uri(components::TopBarIcon::Settings),
        components::icon_uri(components::TopBarIcon::Home),
        components::icon_uri(components::TopBarIcon::Save),
        components::icon_uri(components::TopBarIcon::Open),
    ]
}

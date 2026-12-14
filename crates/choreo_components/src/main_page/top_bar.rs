use egui::Layout;
use egui::Ui;
use egui::vec2;

use super::mappings::top_bar_open_choreo_action;
use crate::choreo_main::actions::ChoreoMainAction;
use crate::choreo_main::state::ChoreoMainState;
use crate::choreo_main::state::InteractionMode;
use crate::material::components::hamburger_toggle_button;
use crate::material::icons as ui_icons;
use crate::material::icons::UiIconKey;
use crate::material::styling::material_typography::TypographyRole;
use crate::nav_bar::toolbar;
use crate::nav_bar::toolbar::Action;
use crate::nav_bar::translations::nav_bar_translations;

use super::layout::GRID_12_PX;
use super::layout::TOP_BAR_HEIGHT_PX;
use super::mappings::top_bar_nav_action;
use super::mappings::top_bar_open_audio_action;
use super::mappings::top_bar_settings_action;

pub(super) fn draw_top_bar(
    ui: &mut Ui,
    state: &ChoreoMainState,
    actions: &mut Vec<ChoreoMainAction>,
) {
    let strings = nav_bar_translations(crate::i18n::locale());
    let compact = ui.available_width() < 384.;
    ui.spacing_mut().item_spacing = if compact {
        egui::Vec2::ZERO
    } else {
        vec2(GRID_12_PX, GRID_12_PX)
    };
    ui.with_layout(Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_height(TOP_BAR_HEIGHT_PX);
        if !compact {
            ui.add_space(GRID_12_PX);
        }
        let nav_response = hamburger_toggle_button::draw(
            ui,
            state.is_nav_open,
            true,
            strings.toggle_navigation_tooltip.as_str(),
            Some(vec2(48.0, 48.0)),
        );
        if nav_response.clicked() {
            actions.push(top_bar_nav_action(state.is_nav_open));
        }
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if !compact {
                ui.add_space(GRID_12_PX);
            }

            if let Some(action) = toolbar::draw(
                ui,
                &strings,
                state.interaction_mode,
                state.is_mode_selection_enabled,
                state.is_choreography_settings_open,
                state.last_opened_choreo_file.as_deref(),
            ) {
                actions.push(match action {
                    Action::OpenArchive => ChoreoMainAction::RequestOpenArchive,
                    Action::Save => ChoreoMainAction::RequestSaveChoreo,
                    Action::SaveAs(format) => ChoreoMainAction::SaveAs(format),
                    Action::OpenChoreo => top_bar_open_choreo_action(),
                    Action::OpenMusic => top_bar_open_audio_action(),
                    Action::OpenFloor => ChoreoMainAction::RequestOpenImage {
                        file_path: String::new(),
                    },
                    Action::Reset => ChoreoMainAction::ResetFloorViewport,
                    Action::Settings => {
                        top_bar_settings_action(state.is_choreography_settings_open)
                    }
                    Action::Mode(mode) => ChoreoMainAction::SelectMode {
                        index: crate::nav_bar::state::mode_index(mode),
                    },
                });
            }
            if (state.interaction_mode.edits_orientation()
                || state.interaction_mode == InteractionMode::MovementSpline)
                && ui.available_width() > 120.0
            {
                let hint = if state.audio_player_state.is_playing {
                    "⏸".to_owned()
                } else if state.interaction_mode == InteractionMode::MovementSpline {
                    strings.spline_gesture_hint
                } else if state.interaction_mode == InteractionMode::HeadPosition
                    && !state
                        .floor_state
                        .rendered_positions
                        .iter()
                        .any(|p| p.orientation_degrees.is_some())
                {
                    format!(
                        "{} → {}",
                        strings.mode_body_orientation, strings.mode_head_position
                    )
                } else {
                    strings.orientation_gesture_hint
                };
                ui.add(egui::Label::new(hint).wrap());
            }
        });
    });
}

#[must_use]
pub fn nav_icon_name(is_nav_open: bool) -> &'static str {
    nav_icon_spec(is_nav_open).token
}

#[must_use]
pub fn top_bar_settings_icon_name() -> &'static str {
    "settings"
}

#[must_use]
pub fn home_icon_name() -> &'static str {
    "fit_to_screen"
}

#[must_use]
pub fn open_image_icon_name() -> &'static str {
    "floor_plan"
}

#[must_use]
pub fn open_audio_icon_name() -> &'static str {
    "file_music"
}

#[must_use]
pub fn nav_icon_svg(is_nav_open: bool) -> &'static str {
    if is_nav_open {
        include_str!("../../assets/icons/Close.svg")
    } else {
        include_str!("../../assets/icons/Menu.svg")
    }
}

#[must_use]
pub fn top_bar_settings_icon_svg() -> &'static str {
    include_str!("../../assets/icons/CogOutline.svg")
}

#[must_use]
pub fn home_icon_svg() -> &'static str {
    include_str!("../../assets/icons/FitToScreenOutline.svg")
}

#[must_use]
pub fn open_image_icon_svg() -> &'static str {
    include_str!("../../assets/icons/FloorPlan.svg")
}

#[must_use]
pub fn open_audio_icon_svg() -> &'static str {
    include_str!("../../assets/icons/FileMusicOutline.svg")
}

#[must_use]
pub fn mode_label(mode_index: i32) -> &'static str {
    let key = crate::nav_bar::state::mode_option_from_index(mode_index)
        .map_or("ModeLabel", crate::nav_bar::ui::mode_label);
    choreo_i18n::translation(crate::i18n::locale(), key).expect("mode label in active locale")
}

#[must_use]
pub fn mode_count() -> i32 {
    crate::nav_bar::state::MODE_OPTIONS.len() as i32
}

#[must_use]
pub const fn mode_label_role() -> TypographyRole {
    TypographyRole::LabelLarge
}

#[must_use]
pub fn top_bar_action_count() -> usize {
    crate::nav_bar::ui::top_bar_action_count()
}

#[must_use]
pub fn top_bar_action_icon_tokens(is_nav_open: bool) -> [&'static str; 6] {
    crate::nav_bar::ui::action_button_tokens(&crate::nav_bar::state::NavBarState {
        is_nav_open,
        ..Default::default()
    })
}

#[must_use]
pub const fn top_bar_action_icon_uris() -> [&'static str; 4] {
    crate::nav_bar::ui::action_button_icon_uris()
}

#[must_use]
pub fn translated_mode_labels(
    strings: &crate::nav_bar::translations::NavBarTranslations,
) -> [&str; crate::nav_bar::state::MODE_OPTIONS.len()] {
    crate::nav_bar::ui::mode_option_labels(strings)
}

fn nav_icon_spec(is_nav_open: bool) -> ui_icons::UiIconSpec {
    if is_nav_open {
        ui_icons::icon(UiIconKey::NavClose)
    } else {
        ui_icons::icon(UiIconKey::NavOpen)
    }
}

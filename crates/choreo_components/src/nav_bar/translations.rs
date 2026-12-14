use crate::i18n::t;

use super::state::InteractionMode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavBarTranslations {
    pub toggle_navigation_tooltip: String,
    pub open_settings_tooltip: String,
    pub reset_floor_viewport_tooltip: String,
    pub open_image_tooltip: String,
    pub open_audio_tooltip: String,
    pub save_label: String,
    pub save_as: String,
    pub archive: String,
    pub open_label: String,
    pub choreography: String,
    pub music: String,
    pub floor_plan: String,
    pub cancel: String,
    pub mode_label: String,
    pub mode_view: String,
    pub mode_move: String,
    pub mode_rotate_around_center: String,
    pub mode_rotate_around_dancer: String,
    pub mode_scale: String,
    pub mode_body_orientation: String,
    pub mode_head_position: String,
    pub mode_movement_spline: String,
    pub orientation_gesture_hint: String,
    pub spline_gesture_hint: String,
}

impl NavBarTranslations {
    #[must_use]
    pub fn file_label<'a>(&'a self, extension: &'a str) -> &'a str {
        match extension {
            "choreo" => &self.choreography,
            "zip" => &self.archive,
            "mp3" => &self.music,
            "svg" => &self.floor_plan,
            other => other,
        }
    }
}

#[must_use]
pub fn nav_bar_translations(locale: &str) -> NavBarTranslations {
    NavBarTranslations {
        toggle_navigation_tooltip: t(locale, "MainToggleNavTooltip"),
        open_settings_tooltip: t(locale, "MainOpenSettingsTooltip"),
        reset_floor_viewport_tooltip: t(locale, "MainHomeTooltip"),
        open_image_tooltip: t(locale, "MainOpenImageTooltip"),
        open_audio_tooltip: t(locale, "MainOpenAudioTooltip"),
        save_label: t(locale, "ScenesSave"),
        save_as: t(locale, "FileSaveAs"),
        archive: t(locale, "FileArchiveLabel"),
        open_label: t(locale, "ScenesOpen"),
        choreography: t(locale, "ChoreographySectionTitle"),
        music: t(locale, "OpenMusicLabel"),
        floor_plan: t(locale, "OpenFloorPlanLabel"),
        cancel: t(locale, "CommonCancel"),
        mode_label: t(locale, "ModeLabel"),
        mode_view: t(locale, "ModeView"),
        mode_move: t(locale, "ModeMove"),
        mode_rotate_around_center: t(locale, "ModeRotateAroundCenter"),
        mode_rotate_around_dancer: t(locale, "ModeRotateAroundDancer"),
        mode_scale: t(locale, "ModeScale"),
        mode_body_orientation: t(locale, "ModeBodyOrientation"),
        mode_head_position: t(locale, "ModeHeadPosition"),
        mode_movement_spline: t(locale, "ModeMovementSpline"),
        orientation_gesture_hint: t(locale, "OrientationGestureHint"),
        spline_gesture_hint: t(locale, "SplineGestureHint"),
    }
}

#[must_use]
pub fn mode_text(strings: &NavBarTranslations, mode: InteractionMode) -> &str {
    match mode {
        InteractionMode::View => strings.mode_view.as_str(),
        InteractionMode::Move => strings.mode_move.as_str(),
        InteractionMode::RotateAroundCenter => strings.mode_rotate_around_center.as_str(),
        InteractionMode::RotateAroundDancer => strings.mode_rotate_around_dancer.as_str(),
        InteractionMode::Scale => strings.mode_scale.as_str(),
        InteractionMode::BodyOrientation => strings.mode_body_orientation.as_str(),
        InteractionMode::HeadPosition => strings.mode_head_position.as_str(),
        InteractionMode::MovementSpline => strings.mode_movement_spline.as_str(),
    }
}

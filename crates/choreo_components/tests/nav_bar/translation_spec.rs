use choreo_components::nav_bar::state::InteractionMode;
use choreo_components::nav_bar::translations::mode_text;
use choreo_components::nav_bar::translations::nav_bar_translations;

macro_rules! check_eq {
    ($errors:expr, $left:expr, $right:expr) => {
        if $left != $right {
            $errors.push(format!(
                "{} != {} (left = {:?}, right = {:?})",
                stringify!($left),
                stringify!($right),
                $left,
                $right
            ));
        }
    };
}

fn assert_no_errors(errors: Vec<String>) {
    assert!(
        errors.is_empty(),
        "Assertion failures:\n{}",
        errors.join("\n")
    );
}

#[test]
fn nav_bar_translations_bind_user_facing_strings() {
    let strings = nav_bar_translations("en");

    let mut errors = Vec::new();

    check_eq!(
        errors,
        strings.toggle_navigation_tooltip,
        "Toggle navigation"
    );
    check_eq!(
        errors,
        strings.open_settings_tooltip,
        "Choreography Settings"
    );
    check_eq!(
        errors,
        strings.reset_floor_viewport_tooltip,
        "Reset floor viewport"
    );
    check_eq!(errors, strings.open_image_tooltip, "Open floor SVG");
    check_eq!(errors, strings.open_audio_tooltip, "Open audio file");
    check_eq!(errors, strings.mode_label, "Mode");
    check_eq!(errors, strings.save_label, "Save");
    check_eq!(errors, strings.archive, "Archive");
    check_eq!(errors, strings.open_label, "Open");
    check_eq!(errors, strings.choreography, "Choreography");
    check_eq!(errors, strings.music, "Music");
    check_eq!(errors, strings.floor_plan, "Floor plan");

    assert_no_errors(errors);
}

#[test]
fn nav_bar_mode_translations_preserve_slint_mapping_intent() {
    let strings = nav_bar_translations("en");

    let mut errors = Vec::new();

    check_eq!(errors, mode_text(&strings, InteractionMode::View), "View");
    check_eq!(errors, mode_text(&strings, InteractionMode::Move), "Move");
    check_eq!(
        errors,
        mode_text(&strings, InteractionMode::RotateAroundCenter),
        "Rotate around center"
    );
    check_eq!(
        errors,
        mode_text(&strings, InteractionMode::RotateAroundDancer),
        "Rotate around dancer"
    );
    check_eq!(errors, mode_text(&strings, InteractionMode::Scale), "Scale");
    check_eq!(
        errors,
        mode_text(&strings, InteractionMode::BodyOrientation),
        "Body orientation"
    );
    check_eq!(
        errors,
        mode_text(&strings, InteractionMode::HeadPosition),
        "Head position"
    );
    check_eq!(
        errors,
        mode_text(&strings, InteractionMode::MovementSpline),
        "Movement spline"
    );
    check_eq!(
        errors,
        strings.spline_gesture_hint,
        "Tap a dancer · Drag a handle · Double-tap dancer to reset"
    );
    check_eq!(
        errors,
        strings.orientation_gesture_hint,
        "Drag to aim · Double-tap to clear"
    );

    assert_no_errors(errors);
}

#[test]
fn picker_text_is_available_for_every_supported_locale() {
    for &locale in choreo_i18n::locales() {
        let strings = nav_bar_translations(locale);
        for label in [
            &strings.open_label,
            &strings.save_label,
            &strings.save_as,
            &strings.music,
            &strings.archive,
            &strings.floor_plan,
            &strings.choreography,
            &strings.cancel,
        ] {
            assert!(!label.trim().is_empty(), "{locale}");
        }
        for key in ["FileSaveAs", "FileOpenFailed", "FileSaveFailed"] {
            assert!(
                choreo_i18n::translation(locale, key).is_some_and(|text| !text.trim().is_empty()),
                "{locale}: {key}"
            );
        }
        for &mode in choreo_components::nav_bar::state::all_modes() {
            assert!(
                !mode_text(&strings, mode).trim().is_empty(),
                "{locale}: {mode:?}"
            );
        }
    }
}

#[test]
fn regional_file_picker_labels_use_the_base_language() {
    let strings = nav_bar_translations(choreo_i18n::resolve_locale("de-AT"));
    assert_eq!(strings.open_label, "Öffnen");
    assert_eq!(strings.save_label, "Speichern");
    assert_eq!(strings.save_as, "Speichern unter");
    assert_eq!(strings.file_label("choreo"), "Choreografie");
    assert_eq!(strings.file_label("zip"), "Archiv");
    assert_eq!(strings.file_label("mp3"), "Musik");
    assert_eq!(strings.file_label("svg"), "Grundriss");
}

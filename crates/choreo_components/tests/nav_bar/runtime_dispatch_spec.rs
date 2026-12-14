use choreo_components::nav_bar::reducer::NavBarEffect;
use choreo_components::nav_bar::runtime::NavBarRuntimeHandlers;
use choreo_components::nav_bar::runtime::dispatch_effects;
use choreo_components::nav_bar::state::InteractionMode;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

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

#[test]
fn runtime_dispatch_consumes_each_effect_once() {
    let open_choreo_count = Arc::new(AtomicUsize::new(0));
    let open_audio_count = Arc::new(AtomicUsize::new(0));
    let open_image_count = Arc::new(AtomicUsize::new(0));
    let reset_count = Arc::new(AtomicUsize::new(0));
    let mode_count = Arc::new(AtomicUsize::new(0));

    let mut handlers = NavBarRuntimeHandlers {
        open_archive_requested: None,
        save_current_requested: None,
        save_requested: None,
        open_choreo_requested: Some(Box::new({
            let count = Arc::clone(&open_choreo_count);
            move |_| {
                count.fetch_add(1, Ordering::SeqCst);
            }
        })),
        open_audio_requested: Some(Box::new({
            let count = Arc::clone(&open_audio_count);
            move |_| {
                count.fetch_add(1, Ordering::SeqCst);
            }
        })),
        open_image_requested: Some(Box::new({
            let count = Arc::clone(&open_image_count);
            move |_| {
                count.fetch_add(1, Ordering::SeqCst);
            }
        })),
        reset_floor_viewport_requested: Some(Box::new({
            let count = Arc::clone(&reset_count);
            move |_| {
                count.fetch_add(1, Ordering::SeqCst);
            }
        })),
        interaction_mode_changed: Some(Box::new({
            let count = Arc::clone(&mode_count);
            move |_| {
                count.fetch_add(1, Ordering::SeqCst);
            }
        })),
    };

    dispatch_effects(
        vec![
            NavBarEffect::OpenChoreoRequested,
            NavBarEffect::OpenAudioRequested,
            NavBarEffect::OpenImageRequested,
            NavBarEffect::ResetFloorViewportRequested,
            NavBarEffect::InteractionModeChanged {
                mode: InteractionMode::Move,
            },
        ],
        &mut handlers,
    );

    let mut errors = Vec::new();

    check_eq!(errors, open_choreo_count.load(Ordering::SeqCst), 1);
    check_eq!(errors, open_audio_count.load(Ordering::SeqCst), 1);
    check_eq!(errors, open_image_count.load(Ordering::SeqCst), 1);
    check_eq!(errors, reset_count.load(Ordering::SeqCst), 1);
    check_eq!(errors, mode_count.load(Ordering::SeqCst), 1);

    assert!(
        errors.is_empty(),
        "Assertion failures:\n{}",
        errors.join("\n")
    );
}

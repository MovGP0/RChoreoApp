#![cfg(target_os = "ios")]

use objc2::MainThreadMarker;
use objc2::MainThreadOnly;
use objc2_ui_kit::UIImpactFeedbackGenerator;
use objc2_ui_kit::UIImpactFeedbackStyle;

use super::HapticFeedback;

#[derive(Default)]
pub struct IosHapticFeedback;

impl IosHapticFeedback {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl HapticFeedback for IosHapticFeedback {
    fn is_supported(&self) -> bool {
        true
    }

    fn perform_click(&self) {
        let Some(main_thread) = MainThreadMarker::new() else {
            return;
        };
        // The shared shell has no UIView to pass to the newer view-based initializer.
        #[allow(deprecated)]
        let generator = UIImpactFeedbackGenerator::initWithStyle(
            UIImpactFeedbackGenerator::alloc(main_thread),
            UIImpactFeedbackStyle::Light,
        );
        generator.prepare();
        generator.impactOccurred();
    }
}

pub type PlatformHapticFeedback = IosHapticFeedback;

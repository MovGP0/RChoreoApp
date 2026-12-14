use super::actions::NavBarAction;
use super::messages::NavBarSenders;
use super::reducer::reduce;
use super::runtime::NavBarRuntimeHandlers;
use super::runtime::dispatch_effects;
use super::state::NavBarState;
use crate::haptics::HapticFeedback;

pub use crate::haptics::HapticFeedback as NavBarHapticFeedback;

pub struct NavBarViewModel {
    pub state: NavBarState,
    runtime_handlers: NavBarRuntimeHandlers,
    haptic_feedback: Option<Box<dyn HapticFeedback>>,
}

impl Default for NavBarViewModel {
    fn default() -> Self {
        Self::new(
            NavBarState::default(),
            NavBarRuntimeHandlers::default(),
            None,
        )
    }
}

impl NavBarViewModel {
    #[must_use]
    pub fn new(
        state: NavBarState,
        runtime_handlers: NavBarRuntimeHandlers,
        haptic_feedback: Option<Box<dyn HapticFeedback>>,
    ) -> Self {
        Self {
            state,
            runtime_handlers,
            haptic_feedback,
        }
    }

    #[must_use]
    pub fn with_senders(senders: NavBarSenders) -> Self {
        let runtime_handlers = NavBarRuntimeHandlers {
            open_archive_requested: Some(Box::new(move || {
                let _ = senders.open_archive_requested.send(());
            })),
            save_current_requested: Some(Box::new(move || {
                let _ = senders.save_current_requested.send(());
            })),
            save_requested: Some(Box::new(move |command| {
                let _ = senders.save_requested.send(command);
            })),
            open_choreo_requested: Some(Box::new(move |command| {
                let _ = senders.open_choreo_requested.send(command);
            })),
            open_audio_requested: Some(Box::new(move |command| {
                let _ = senders.open_audio_requested.send(command);
            })),
            open_image_requested: Some(Box::new(move |command| {
                let _ = senders.open_image_requested.send(command);
            })),
            reset_floor_viewport_requested: Some(Box::new(move |command| {
                let _ = senders.reset_floor_viewport_requested.send(command);
            })),
            interaction_mode_changed: Some(Box::new(move |command| {
                let _ = senders.interaction_mode_changed.send(command);
            })),
        };
        Self::new(NavBarState::default(), runtime_handlers, None)
    }

    pub fn dispatch(&mut self, action: NavBarAction) {
        if emits_click_feedback(&action) {
            self.perform_click();
        }
        let effects = reduce(&mut self.state, action);
        dispatch_effects(effects, &mut self.runtime_handlers);
    }

    fn perform_click(&self) {
        if let Some(haptic) = &self.haptic_feedback
            && haptic.is_supported()
        {
            haptic.perform_click();
        }
    }
}

/// Nav-bar click feedback matches the original view-model parity only for
/// command/toggle actions that explicitly invoked `perform_click`.
#[must_use]
pub fn emits_click_feedback(action: &NavBarAction) -> bool {
    matches!(
        action,
        NavBarAction::SaveCurrent
            | NavBarAction::OpenArchive
            | NavBarAction::SaveAs(_)
            | NavBarAction::OpenChoreo
            | NavBarAction::OpenAudio
            | NavBarAction::OpenImage
            | NavBarAction::CloseChoreographySettings
            | NavBarAction::ToggleChoreographySettings
            | NavBarAction::ResetFloorViewport
    )
}

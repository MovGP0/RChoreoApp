use super::messages::InteractionModeChangedCommand;
use super::messages::OpenAudioRequestedCommand;
use super::messages::OpenChoreoRequestedCommand;
use super::messages::OpenImageRequestedCommand;
use super::messages::ResetFloorViewportRequestedCommand;
use super::reducer::NavBarEffect;

#[derive(Default)]
pub struct NavBarRuntimeHandlers {
    pub open_archive_requested: Option<Box<dyn FnMut()>>,
    pub save_current_requested: Option<Box<dyn FnMut()>>,
    pub save_requested: Option<Box<dyn FnMut(crate::choreo_main::actions::SaveFormat)>>,
    pub open_choreo_requested: Option<Box<dyn FnMut(OpenChoreoRequestedCommand)>>,
    pub open_audio_requested: Option<Box<dyn FnMut(OpenAudioRequestedCommand)>>,
    pub open_image_requested: Option<Box<dyn FnMut(OpenImageRequestedCommand)>>,
    pub reset_floor_viewport_requested: Option<Box<dyn FnMut(ResetFloorViewportRequestedCommand)>>,
    pub interaction_mode_changed: Option<Box<dyn FnMut(InteractionModeChangedCommand)>>,
}

pub fn dispatch_effect(effect: NavBarEffect, handlers: &mut NavBarRuntimeHandlers) {
    match effect {
        NavBarEffect::SaveRequested(format) => {
            if let Some(handler) = handlers.save_requested.as_mut() {
                handler(format);
            }
        }
        NavBarEffect::OpenArchiveRequested => {
            if let Some(handler) = handlers.open_archive_requested.as_mut() {
                handler();
            }
        }
        NavBarEffect::SaveCurrentRequested => {
            if let Some(handler) = handlers.save_current_requested.as_mut() {
                handler();
            }
        }
        NavBarEffect::OpenChoreoRequested => {
            if let Some(handler) = handlers.open_choreo_requested.as_mut() {
                handler(OpenChoreoRequestedCommand);
            }
        }
        NavBarEffect::OpenAudioRequested => {
            if let Some(handler) = handlers.open_audio_requested.as_mut() {
                handler(OpenAudioRequestedCommand);
            }
        }
        NavBarEffect::OpenImageRequested => {
            if let Some(handler) = handlers.open_image_requested.as_mut() {
                handler(OpenImageRequestedCommand);
            }
        }
        NavBarEffect::ResetFloorViewportRequested => {
            if let Some(handler) = handlers.reset_floor_viewport_requested.as_mut() {
                handler(ResetFloorViewportRequestedCommand);
            }
        }
        NavBarEffect::InteractionModeChanged { mode } => {
            if let Some(handler) = handlers.interaction_mode_changed.as_mut() {
                handler(InteractionModeChangedCommand { mode });
            }
        }
    }
}

pub fn dispatch_effects(effects: Vec<NavBarEffect>, handlers: &mut NavBarRuntimeHandlers) {
    for effect in effects {
        dispatch_effect(effect, handlers);
    }
}

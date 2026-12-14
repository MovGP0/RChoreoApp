use super::state::InteractionMode;
use super::state::SceneState;
use crate::audio_player::actions::AudioPlayerAction;
use crate::choreography_settings::actions::ChoreographySettingsAction;
use crate::dancers::actions::DancersAction;
use crate::floor::actions::FloorAction;
use crate::observability::TraceContext;
use crate::settings::actions::SettingsAction;
use std::fmt::Debug;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenChoreoRequested {
    pub file_path: Option<String>,
    pub file_name: Option<String>,
    pub contents: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveFormat {
    Choreography,
    Archive,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveChoreoRequested {
    Current(String),
    As(SaveFormat),
}

#[derive(Debug, Clone, PartialEq)]
pub struct OpenAudioRequested {
    pub file_path: String,
    pub trace_context: Option<TraceContext>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenSvgFileCommand {
    pub file_path: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ChoreoMainAction {
    Initialize,
    ToggleNav,
    CloseNav,
    OpenSettings,
    CloseSettings,
    OpenAudioPanel,
    CloseAudioPanel,
    SelectMode {
        index: i32,
    },
    TransformDancers {
        scene_index: usize,
        mode: InteractionMode,
        position_index: usize,
        start: crate::floor::state::Point,
        end: crate::floor::state::Point,
    },
    SetMovementSpline {
        scene_index: usize,
        dancer_key: String,
        controls: Option<[crate::floor::state::FloorPosition; 2]>,
    },
    SetDancerAngle {
        scene_index: usize,
        position_index: usize,
        degrees: Option<f64>,
    },
    ResetFloorViewport,
    NavigateToSettings,
    NavigateToMain,
    NavigateToDancers,
    ShowDialog {
        content: Option<String>,
    },
    HideDialog,
    RequestOpenArchive,
    RequestOpenChoreo(OpenChoreoRequested),
    RequestSaveChoreo,
    SaveAs(SaveFormat),
    RequestOpenAudio(OpenAudioRequested),
    RequestOpenImage {
        file_path: String,
    },
    ApplyOpenSvgFile(OpenSvgFileCommand),
    RestoreLastOpenedSvg {
        file_path: Option<String>,
        path_exists: bool,
    },
    ApplyInteractionMode {
        mode: InteractionMode,
        selected_positions_count: usize,
    },
    SetScenes {
        scenes: Vec<SceneState>,
    },
    UpdateSceneSearchText(String),
    InsertScene {
        insert_after: bool,
    },
    DeleteSelectedScene,
    SelectScene {
        index: usize,
    },
    UpdateAudioPosition {
        seconds: f64,
    },
    LinkSelectedSceneToAudioPosition,
    FloorAction(FloorAction),
    AudioPlayerAction(AudioPlayerAction),
    ChoreographySettingsAction(ChoreographySettingsAction),
    SettingsAction(SettingsAction),
    DancersAction(DancersAction),
    ClearOutgoingCommands,
}

impl ChoreoMainAction {
    #[must_use]
    pub fn with_trace_context_from_current_span(self) -> Self {
        match self {
            Self::RequestOpenAudio(mut request) => {
                if request.trace_context.is_none() {
                    request.trace_context = crate::observability::current_trace_context();
                }
                Self::RequestOpenAudio(request)
            }
            _ => self,
        }
    }

    #[must_use]
    pub const fn starts_user_trace_span(&self) -> bool {
        match self {
            Self::ToggleNav
            | Self::CloseNav
            | Self::OpenSettings
            | Self::CloseSettings
            | Self::OpenAudioPanel
            | Self::CloseAudioPanel
            | Self::SelectMode { .. }
            | Self::ResetFloorViewport
            | Self::NavigateToSettings
            | Self::NavigateToMain
            | Self::NavigateToDancers
            | Self::ShowDialog { .. }
            | Self::HideDialog
            | Self::SaveAs(_)
            | Self::RequestOpenArchive
            | Self::RequestOpenChoreo(_)
            | Self::RequestSaveChoreo
            | Self::RequestOpenAudio(_)
            | Self::RequestOpenImage { .. }
            | Self::UpdateSceneSearchText(_)
            | Self::InsertScene { .. }
            | Self::DeleteSelectedScene
            | Self::SelectScene { .. }
            | Self::TransformDancers { .. }
            | Self::SetMovementSpline { .. }
            | Self::SetDancerAngle { .. }
            | Self::LinkSelectedSceneToAudioPosition => true,
            Self::FloorAction(action) => action.starts_user_trace_span(),
            Self::AudioPlayerAction(action) => action.starts_user_trace_span(),
            Self::ChoreographySettingsAction(action) => action.starts_user_trace_span(),
            Self::SettingsAction(action) => action.starts_user_trace_span(),
            Self::DancersAction(action) => action.starts_user_trace_span(),
            Self::Initialize
            | Self::ApplyOpenSvgFile(_)
            | Self::RestoreLastOpenedSvg { .. }
            | Self::ApplyInteractionMode { .. }
            | Self::SetScenes { .. }
            | Self::UpdateAudioPosition { .. }
            | Self::ClearOutgoingCommands => false,
        }
    }

    #[must_use]
    pub fn trace_action_type(&self) -> String {
        match self {
            Self::FloorAction(action) => prefixed_trace_name("floor", action),
            Self::AudioPlayerAction(action) => prefixed_trace_name("audio_player", action),
            Self::ChoreographySettingsAction(action) => {
                prefixed_trace_name("choreography_settings", action)
            }
            Self::SettingsAction(action) => prefixed_trace_name("settings", action),
            Self::DancersAction(action) => prefixed_trace_name("dancers", action),
            _ => prefixed_trace_name("choreo_main", self),
        }
    }

    #[must_use]
    pub const fn trace_source_component(&self) -> &'static str {
        match self {
            Self::FloorAction(action) => action.trace_source_component(),
            Self::AudioPlayerAction(action) => action.trace_source_component(),
            Self::ChoreographySettingsAction(action) => action.trace_source_component(),
            Self::SettingsAction(action) => action.trace_source_component(),
            Self::DancersAction(action) => action.trace_source_component(),
            Self::OpenAudioPanel | Self::CloseAudioPanel => "audio_player",
            Self::NavigateToSettings => "settings.navigation",
            Self::NavigateToDancers => "dancers.navigation",
            Self::InsertScene { .. }
            | Self::DeleteSelectedScene
            | Self::LinkSelectedSceneToAudioPosition
            | Self::RequestSaveChoreo
            | Self::SetScenes { .. } => "scenes",
            Self::TransformDancers { .. } => "floor.positions",
            Self::SetMovementSpline { .. } => "floor.spline",
            Self::SetDancerAngle { .. } => "floor.orientation",
            Self::SelectScene { .. } => "scenes.list",
            Self::UpdateSceneSearchText(_) => "scenes.search",
            Self::ToggleNav
            | Self::CloseNav
            | Self::OpenSettings
            | Self::CloseSettings
            | Self::SelectMode { .. }
            | Self::ResetFloorViewport
            | Self::SaveAs(_)
            | Self::RequestOpenArchive
            | Self::RequestOpenChoreo(_)
            | Self::RequestOpenAudio(_)
            | Self::RequestOpenImage { .. }
            | Self::ApplyOpenSvgFile(_)
            | Self::RestoreLastOpenedSvg { .. }
            | Self::ApplyInteractionMode { .. } => "main_page.top_bar",
            Self::Initialize
            | Self::NavigateToMain
            | Self::ShowDialog { .. }
            | Self::HideDialog
            | Self::UpdateAudioPosition { .. }
            | Self::ClearOutgoingCommands => "choreo_main",
        }
    }
}

fn prefixed_trace_name(prefix: &'static str, action: &impl Debug) -> String {
    format!("{prefix}.{}", trace_variant_name(action))
}

fn trace_variant_name(action: &impl Debug) -> String {
    let text = format!("{action:?}");
    let end = text.find([' ', '(', '{']).unwrap_or(text.len());
    text[..end].to_string()
}

#[cfg(test)]
mod tests {
    use crate::audio_player::actions::AudioPlayerAction;
    use crate::floor::actions::FloorAction;
    use crate::observability::TraceContext;
    use crate::settings::actions::SettingsAction;

    use super::ChoreoMainAction;
    use super::OpenAudioRequested;

    #[test]
    fn trace_action_type_uses_nested_component_name() {
        let action = ChoreoMainAction::AudioPlayerAction(AudioPlayerAction::TogglePlayPause);

        assert_eq!(action.trace_action_type(), "audio_player.TogglePlayPause");
    }

    #[test]
    fn trace_action_type_does_not_include_struct_payload_values() {
        let action = ChoreoMainAction::SettingsAction(SettingsAction::UpdatePrimaryColorHex {
            value: "#11223344".to_string(),
        });

        assert_eq!(action.trace_action_type(), "settings.UpdatePrimaryColorHex");
    }

    #[test]
    fn trace_source_component_maps_scene_actions_to_scene_list() {
        let action = ChoreoMainAction::SelectScene { index: 4 };

        assert_eq!(action.trace_source_component(), "scenes.list");
    }

    #[test]
    fn draw_floor_does_not_start_user_trace_span() {
        let action = ChoreoMainAction::FloorAction(FloorAction::DrawFloor);

        assert!(!action.starts_user_trace_span());
    }

    #[test]
    fn pointer_pressed_starts_user_trace_span() {
        let action = ChoreoMainAction::FloorAction(FloorAction::PointerPressed {
            point: crate::floor::state::Point::new(12.0, 24.0),
        });

        assert!(action.starts_user_trace_span());
    }

    #[test]
    fn audio_preview_change_does_not_start_user_trace_span() {
        let action =
            ChoreoMainAction::AudioPlayerAction(AudioPlayerAction::PositionPreviewChanged {
                position: 12.0,
            });

        assert!(!action.starts_user_trace_span());
    }

    #[test]
    fn audio_link_action_preserves_nested_trace_source() {
        let action = ChoreoMainAction::AudioPlayerAction(AudioPlayerAction::LinkSceneToPosition);

        assert_eq!(action.trace_source_component(), "audio_player.transport");
    }

    #[test]
    fn settings_color_action_preserves_nested_trace_source() {
        let action = ChoreoMainAction::SettingsAction(SettingsAction::UpdatePrimaryColorHex {
            value: "#11223344".to_string(),
        });

        assert_eq!(action.trace_source_component(), "settings.color");
    }

    #[test]
    fn scene_row_selection_uses_list_trace_source() {
        let action = ChoreoMainAction::SelectScene { index: 4 };

        assert_eq!(action.trace_source_component(), "scenes.list");
    }

    #[test]
    fn open_audio_request_keeps_existing_trace_context() {
        let trace_context = TraceContext {
            trace_id_hex: Some("11111111111111111111111111111111".to_string()),
            span_id_hex: Some("2222222222222222".to_string()),
        };
        let action = ChoreoMainAction::RequestOpenAudio(OpenAudioRequested {
            file_path: "song.wav".to_string(),
            trace_context: Some(trace_context.clone()),
        });
        let ChoreoMainAction::RequestOpenAudio(request) =
            action.with_trace_context_from_current_span()
        else {
            panic!("expected open audio request");
        };

        assert_eq!(request.trace_context, Some(trace_context));
    }
}

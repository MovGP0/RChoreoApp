#[derive(Debug, Clone, PartialEq)]
pub enum AudioPlayerAction {
    Initialize,
    TogglePlayPause,
    Stop,
    SeekToPosition {
        position: f64,
    },
    PositionDragStarted,
    PositionPreviewChanged {
        position: f64,
    },
    PositionDragCompleted {
        position: f64,
    },
    PlayerPositionSampled {
        position: f64,
    },
    SpeedChanged {
        speed: f64,
    },
    SetScenes {
        scenes: Vec<super::state::AudioPlayerScene>,
        selected_scene_id: Option<i32>,
        choreography_scenes: Vec<super::state::AudioPlayerChoreographyScene>,
    },
    UpdateTicksAndLinkState,
    LinkSceneToPosition,
    OpenAudioFile {
        file_path: String,
        file_exists: bool,
    },
    CloseAudioFile,
    PublishPositionIfChanged,
}

impl AudioPlayerAction {
    #[must_use]
    pub const fn starts_user_trace_span(&self) -> bool {
        match self {
            Self::TogglePlayPause
            | Self::Stop
            | Self::SeekToPosition { .. }
            | Self::PositionDragStarted
            | Self::PositionDragCompleted { .. }
            | Self::SpeedChanged { .. }
            | Self::LinkSceneToPosition => true,
            Self::Initialize
            | Self::PositionPreviewChanged { .. }
            | Self::PlayerPositionSampled { .. }
            | Self::SetScenes { .. }
            | Self::UpdateTicksAndLinkState
            | Self::OpenAudioFile { .. }
            | Self::CloseAudioFile
            | Self::PublishPositionIfChanged => false,
        }
    }

    #[must_use]
    pub const fn trace_source_component(&self) -> &'static str {
        match self {
            Self::TogglePlayPause | Self::Stop | Self::LinkSceneToPosition => {
                "audio_player.transport"
            }
            Self::SeekToPosition { .. }
            | Self::PositionDragStarted
            | Self::PositionPreviewChanged { .. }
            | Self::PositionDragCompleted { .. }
            | Self::PlayerPositionSampled { .. } => "audio_player.position_slider",
            Self::SpeedChanged { .. } => "audio_player.speed_slider",
            Self::Initialize
            | Self::SetScenes { .. }
            | Self::UpdateTicksAndLinkState
            | Self::OpenAudioFile { .. }
            | Self::CloseAudioFile
            | Self::PublishPositionIfChanged => "audio_player",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AudioPlayerAction;

    #[test]
    fn position_preview_changed_does_not_start_user_trace_span() {
        let action = AudioPlayerAction::PositionPreviewChanged { position: 12.0 };

        assert!(!action.starts_user_trace_span());
    }

    #[test]
    fn play_pause_reports_transport_trace_source() {
        let action = AudioPlayerAction::TogglePlayPause;

        assert_eq!(action.trace_source_component(), "audio_player.transport");
    }
}

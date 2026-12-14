use super::state::InteractionMode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NavBarAction {
    Initialize,
    SetModeSelectionEnabled { enabled: bool },
    ToggleNavigation,
    CloseNavigation,
    ToggleChoreographySettings,
    CloseChoreographySettings,
    SetAudioPlayerOpened { is_open: bool },
    SetFloorSvgOverlayOpened { is_open: bool },
    SetSelectedMode { mode: InteractionMode },
    SaveAs(crate::choreo_main::actions::SaveFormat),
    SaveCurrent,
    OpenArchive,
    OpenChoreo,
    OpenAudio,
    OpenImage,
    ResetFloorViewport,
}

impl NavBarAction {
    #[must_use]
    pub const fn starts_user_trace_span(&self) -> bool {
        match self {
            Self::ToggleNavigation
            | Self::CloseNavigation
            | Self::ToggleChoreographySettings
            | Self::CloseChoreographySettings
            | Self::SetSelectedMode { .. }
            | Self::SaveAs(_)
            | Self::SaveCurrent
            | Self::OpenArchive
            | Self::OpenChoreo
            | Self::OpenAudio
            | Self::OpenImage
            | Self::ResetFloorViewport => true,
            Self::Initialize
            | Self::SetModeSelectionEnabled { .. }
            | Self::SetAudioPlayerOpened { .. }
            | Self::SetFloorSvgOverlayOpened { .. } => false,
        }
    }

    #[must_use]
    pub const fn trace_source_component(&self) -> &'static str {
        match self {
            Self::SetSelectedMode { .. } => "nav_bar.mode_selector",
            Self::ToggleNavigation
            | Self::CloseNavigation
            | Self::ToggleChoreographySettings
            | Self::CloseChoreographySettings
            | Self::SaveAs(_)
            | Self::SaveCurrent
            | Self::OpenArchive
            | Self::OpenChoreo
            | Self::OpenAudio
            | Self::OpenImage
            | Self::ResetFloorViewport => "nav_bar.buttons",
            Self::Initialize
            | Self::SetModeSelectionEnabled { .. }
            | Self::SetAudioPlayerOpened { .. }
            | Self::SetFloorSvgOverlayOpened { .. } => "nav_bar",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::NavBarAction;

    #[test]
    fn mode_selection_starts_user_trace_span() {
        let action = NavBarAction::SetSelectedMode {
            mode: crate::nav_bar::state::InteractionMode::Move,
        };

        assert!(action.starts_user_trace_span());
    }
}

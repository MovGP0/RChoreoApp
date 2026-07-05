use choreo_models::ChoreographyModel;

#[derive(Debug, Clone, PartialEq)]
pub enum ScenesAction {
    RequestOpenChoreography,
    RequestSaveChoreography,
    NavigateToSettings,
    NavigateToDancerSettings,
    LoadScenes {
        choreography: Box<ChoreographyModel>,
    },
    ReloadScenes,
    UpdateSearchText(String),
    InsertScene {
        insert_after: bool,
    },
    SelectScene {
        index: usize,
    },
    SelectSceneFromAudioPosition {
        position_seconds: f64,
    },
    ApplyPlacementModeForSelected,
    SyncShowTimestampsFromChoreography,
    UpdateShowTimestamps(bool),
    OpenDeleteSceneDialog,
    CancelDeleteSceneDialog,
    ConfirmDeleteSceneDialog,
    OpenCopyScenePositionsDialog,
    CancelCopyScenePositionsDialog,
    ConfirmCopyScenePositionsDialog {
        copy_positions: bool,
    },
    OpenChoreography {
        choreography: Box<ChoreographyModel>,
        file_path: Option<String>,
        file_name: Option<String>,
        audio_path: Option<String>,
    },
    SaveChoreography,
    ClearEphemeralOutputs,
}

impl ScenesAction {
    #[must_use]
    pub const fn starts_user_trace_span(&self) -> bool {
        match self {
            Self::RequestOpenChoreography
            | Self::RequestSaveChoreography
            | Self::NavigateToSettings
            | Self::NavigateToDancerSettings
            | Self::UpdateSearchText(_)
            | Self::InsertScene { .. }
            | Self::SelectScene { .. }
            | Self::ApplyPlacementModeForSelected
            | Self::OpenDeleteSceneDialog
            | Self::CancelDeleteSceneDialog
            | Self::ConfirmDeleteSceneDialog
            | Self::OpenCopyScenePositionsDialog
            | Self::CancelCopyScenePositionsDialog
            | Self::ConfirmCopyScenePositionsDialog { .. }
            | Self::SaveChoreography => true,
            Self::LoadScenes { .. }
            | Self::ReloadScenes
            | Self::SelectSceneFromAudioPosition { .. }
            | Self::SyncShowTimestampsFromChoreography
            | Self::UpdateShowTimestamps(_)
            | Self::OpenChoreography { .. }
            | Self::ClearEphemeralOutputs => false,
        }
    }

    #[must_use]
    pub const fn trace_source_component(&self) -> &'static str {
        match self {
            Self::RequestOpenChoreography
            | Self::RequestSaveChoreography
            | Self::NavigateToSettings
            | Self::NavigateToDancerSettings
            | Self::InsertScene { .. }
            | Self::ApplyPlacementModeForSelected
            | Self::SaveChoreography => "scenes.toolbar",
            Self::UpdateSearchText(_) => "scenes.search",
            Self::SelectScene { .. } | Self::SelectSceneFromAudioPosition { .. } => "scenes.list",
            Self::OpenDeleteSceneDialog
            | Self::CancelDeleteSceneDialog
            | Self::ConfirmDeleteSceneDialog => "scenes.delete_dialog",
            Self::OpenCopyScenePositionsDialog
            | Self::CancelCopyScenePositionsDialog
            | Self::ConfirmCopyScenePositionsDialog { .. } => "scenes.copy_dialog",
            Self::LoadScenes { .. }
            | Self::ReloadScenes
            | Self::SyncShowTimestampsFromChoreography
            | Self::UpdateShowTimestamps(_)
            | Self::OpenChoreography { .. }
            | Self::ClearEphemeralOutputs => "scenes",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ScenesAction;

    #[test]
    fn scene_row_selection_reports_list_trace_source() {
        let action = ScenesAction::SelectScene { index: 2 };

        assert_eq!(action.trace_source_component(), "scenes.list");
    }

    #[test]
    fn search_text_update_starts_user_trace_span() {
        let action = ScenesAction::UpdateSearchText("intro".to_string());

        assert!(action.starts_user_trace_span());
    }
}

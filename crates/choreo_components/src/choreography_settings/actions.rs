use choreo_master_mobile_json::Color;
use choreo_models::ChoreographyModel;

use super::messages::ChoreographySettingsCommand;
use super::messages::UpdateSelectedSceneCommand;
use super::state::SelectedSceneState;

#[derive(Debug, Clone, PartialEq)]
pub enum UpdateSelectedSceneAction {
    SyncFromSelected,
    SceneName(String),
    SceneText(String),
    SceneFixedPositions(bool),
    SceneColor(Color),
    SceneTimestamp { has_timestamp: bool, seconds: f64 },
}

#[derive(Debug, Clone, PartialEq)]
pub enum ChoreographySettingsAction {
    LoadChoreography {
        choreography: Box<ChoreographyModel>,
        selected_scene: Option<SelectedSceneState>,
    },
    LoadSettingsPreferences {
        show_timestamps: bool,
        positions_at_side: bool,
        snap_to_grid: bool,
    },
    InitializeDrawPathFrom(bool),
    InitializeDrawPathTo(bool),
    InitializeShowLegend(bool),
    InitializeShowTimestamps(bool),
    InitializePositionsAtSide(bool),
    InitializeSnapToGrid(bool),
    UpdateComment(String),
    UpdateName(String),
    UpdateSubtitle(String),
    UpdateDate {
        year: i32,
        month: u8,
        day: u8,
    },
    UpdateVariation(String),
    UpdateAuthor(String),
    UpdateDescription(String),
    UpdateFloorFront(i32),
    UpdateFloorBack(i32),
    UpdateFloorLeft(i32),
    UpdateFloorRight(i32),
    UpdateGridResolution(i32),
    UpdateDrawPathFrom(bool),
    UpdateDrawPathTo(bool),
    UpdateGridLines(bool),
    UpdateSnapToGrid(bool),
    UpdateShowTimestamps(bool),
    UpdateShowLegend(bool),
    UpdatePositionsAtSide(bool),
    UpdateTransparency(f64),
    UpdateFloorColor(Color),
    UpdateSelectedScene(UpdateSelectedSceneAction),
    ClearEphemeralOutputs,
}

impl UpdateSelectedSceneAction {
    #[must_use]
    pub const fn starts_user_trace_span(&self) -> bool {
        match self {
            Self::SceneName(_)
            | Self::SceneText(_)
            | Self::SceneFixedPositions(_)
            | Self::SceneColor(_)
            | Self::SceneTimestamp { .. } => true,
            Self::SyncFromSelected => false,
        }
    }
}

impl ChoreographySettingsAction {
    #[must_use]
    pub const fn starts_user_trace_span(&self) -> bool {
        match self {
            Self::UpdateComment(_)
            | Self::UpdateName(_)
            | Self::UpdateSubtitle(_)
            | Self::UpdateDate { .. }
            | Self::UpdateVariation(_)
            | Self::UpdateAuthor(_)
            | Self::UpdateDescription(_)
            | Self::UpdateFloorFront(_)
            | Self::UpdateFloorBack(_)
            | Self::UpdateFloorLeft(_)
            | Self::UpdateFloorRight(_)
            | Self::UpdateGridResolution(_)
            | Self::UpdateDrawPathFrom(_)
            | Self::UpdateDrawPathTo(_)
            | Self::UpdateGridLines(_)
            | Self::UpdateSnapToGrid(_)
            | Self::UpdateShowTimestamps(_)
            | Self::UpdateShowLegend(_)
            | Self::UpdatePositionsAtSide(_)
            | Self::UpdateTransparency(_)
            | Self::UpdateFloorColor(_) => true,
            Self::UpdateSelectedScene(action) => action.starts_user_trace_span(),
            Self::LoadChoreography { .. }
            | Self::LoadSettingsPreferences { .. }
            | Self::InitializeDrawPathFrom(_)
            | Self::InitializeDrawPathTo(_)
            | Self::InitializeShowLegend(_)
            | Self::InitializeShowTimestamps(_)
            | Self::InitializePositionsAtSide(_)
            | Self::InitializeSnapToGrid(_)
            | Self::ClearEphemeralOutputs => false,
        }
    }

    #[must_use]
    pub const fn trace_source_component(&self) -> &'static str {
        match self {
            Self::UpdateComment(_)
            | Self::UpdateName(_)
            | Self::UpdateSubtitle(_)
            | Self::UpdateDate { .. }
            | Self::UpdateVariation(_)
            | Self::UpdateAuthor(_)
            | Self::UpdateDescription(_)
            | Self::UpdateTransparency(_) => "choreography_settings.choreo_info",
            Self::UpdateFloorFront(_)
            | Self::UpdateFloorBack(_)
            | Self::UpdateFloorLeft(_)
            | Self::UpdateFloorRight(_)
            | Self::UpdateGridResolution(_)
            | Self::UpdateFloorColor(_) => "choreography_settings.floor",
            Self::UpdateDrawPathFrom(_)
            | Self::UpdateDrawPathTo(_)
            | Self::UpdateGridLines(_)
            | Self::UpdateSnapToGrid(_)
            | Self::UpdateShowTimestamps(_)
            | Self::UpdateShowLegend(_)
            | Self::UpdatePositionsAtSide(_) => "choreography_settings.display",
            Self::UpdateSelectedScene(_) => "choreography_settings.selected_scene",
            Self::LoadChoreography { .. }
            | Self::LoadSettingsPreferences { .. }
            | Self::InitializeDrawPathFrom(_)
            | Self::InitializeDrawPathTo(_)
            | Self::InitializeShowLegend(_)
            | Self::InitializeShowTimestamps(_)
            | Self::InitializePositionsAtSide(_)
            | Self::InitializeSnapToGrid(_)
            | Self::ClearEphemeralOutputs => "choreography_settings",
        }
    }
}

#[must_use]
pub fn from_command(command: ChoreographySettingsCommand) -> ChoreographySettingsAction {
    match command {
        ChoreographySettingsCommand::LoadChoreography {
            choreography,
            selected_scene,
        } => ChoreographySettingsAction::LoadChoreography {
            choreography,
            selected_scene,
        },
        ChoreographySettingsCommand::LoadSettingsPreferences {
            show_timestamps,
            positions_at_side,
            snap_to_grid,
        } => ChoreographySettingsAction::LoadSettingsPreferences {
            show_timestamps,
            positions_at_side,
            snap_to_grid,
        },
        ChoreographySettingsCommand::UpdateComment(value) => {
            ChoreographySettingsAction::UpdateComment(value)
        }
        ChoreographySettingsCommand::UpdateName(value) => {
            ChoreographySettingsAction::UpdateName(value)
        }
        ChoreographySettingsCommand::UpdateSubtitle(value) => {
            ChoreographySettingsAction::UpdateSubtitle(value)
        }
        ChoreographySettingsCommand::UpdateDate(value) => ChoreographySettingsAction::UpdateDate {
            year: value.year,
            month: value.month,
            day: value.day,
        },
        ChoreographySettingsCommand::UpdateVariation(value) => {
            ChoreographySettingsAction::UpdateVariation(value)
        }
        ChoreographySettingsCommand::UpdateAuthor(value) => {
            ChoreographySettingsAction::UpdateAuthor(value)
        }
        ChoreographySettingsCommand::UpdateDescription(value) => {
            ChoreographySettingsAction::UpdateDescription(value)
        }
        ChoreographySettingsCommand::UpdateFloorFront(value) => {
            ChoreographySettingsAction::UpdateFloorFront(value)
        }
        ChoreographySettingsCommand::UpdateFloorBack(value) => {
            ChoreographySettingsAction::UpdateFloorBack(value)
        }
        ChoreographySettingsCommand::UpdateFloorLeft(value) => {
            ChoreographySettingsAction::UpdateFloorLeft(value)
        }
        ChoreographySettingsCommand::UpdateFloorRight(value) => {
            ChoreographySettingsAction::UpdateFloorRight(value)
        }
        ChoreographySettingsCommand::UpdateGridResolution(value) => {
            ChoreographySettingsAction::UpdateGridResolution(value)
        }
        ChoreographySettingsCommand::UpdateDrawPathFrom(value) => {
            ChoreographySettingsAction::UpdateDrawPathFrom(value)
        }
        ChoreographySettingsCommand::UpdateDrawPathTo(value) => {
            ChoreographySettingsAction::UpdateDrawPathTo(value)
        }
        ChoreographySettingsCommand::UpdateGridLines(value) => {
            ChoreographySettingsAction::UpdateGridLines(value)
        }
        ChoreographySettingsCommand::UpdateSnapToGrid(value) => {
            ChoreographySettingsAction::UpdateSnapToGrid(value)
        }
        ChoreographySettingsCommand::UpdateShowTimestamps(value) => {
            ChoreographySettingsAction::UpdateShowTimestamps(value)
        }
        ChoreographySettingsCommand::UpdateShowLegend(value) => {
            ChoreographySettingsAction::UpdateShowLegend(value)
        }
        ChoreographySettingsCommand::UpdatePositionsAtSide(value) => {
            ChoreographySettingsAction::UpdatePositionsAtSide(value)
        }
        ChoreographySettingsCommand::UpdateTransparency(value) => {
            ChoreographySettingsAction::UpdateTransparency(value)
        }
        ChoreographySettingsCommand::UpdateFloorColor(value) => {
            ChoreographySettingsAction::UpdateFloorColor(value)
        }
        ChoreographySettingsCommand::UpdateSelectedScene(command) => {
            ChoreographySettingsAction::UpdateSelectedScene(from_selected_scene_command(command))
        }
        ChoreographySettingsCommand::ClearEphemeralOutputs => {
            ChoreographySettingsAction::ClearEphemeralOutputs
        }
    }
}

#[must_use]
pub fn from_selected_scene_command(
    command: UpdateSelectedSceneCommand,
) -> UpdateSelectedSceneAction {
    match command {
        UpdateSelectedSceneCommand::SyncFromSelected => UpdateSelectedSceneAction::SyncFromSelected,
        UpdateSelectedSceneCommand::SceneName(value) => UpdateSelectedSceneAction::SceneName(value),
        UpdateSelectedSceneCommand::SceneText(value) => UpdateSelectedSceneAction::SceneText(value),
        UpdateSelectedSceneCommand::SceneFixedPositions(value) => {
            UpdateSelectedSceneAction::SceneFixedPositions(value)
        }
        UpdateSelectedSceneCommand::SceneColor(value) => {
            UpdateSelectedSceneAction::SceneColor(value)
        }
        UpdateSelectedSceneCommand::SceneTimestamp {
            has_timestamp,
            seconds,
        } => UpdateSelectedSceneAction::SceneTimestamp {
            has_timestamp,
            seconds,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::ChoreographySettingsAction;
    use super::UpdateSelectedSceneAction;

    #[test]
    fn selected_scene_name_edit_starts_user_trace_span() {
        let action = ChoreographySettingsAction::UpdateSelectedScene(
            UpdateSelectedSceneAction::SceneName("Intro".to_string()),
        );

        assert!(action.starts_user_trace_span());
    }

    #[test]
    fn choreography_name_edit_reports_choreo_info_trace_source() {
        let action = ChoreographySettingsAction::UpdateName("Routine".to_string());

        assert_eq!(
            action.trace_source_component(),
            "choreography_settings.choreo_info"
        );
    }
}

use choreo_master_mobile_json::Color;

#[derive(Debug, Clone, PartialEq)]
pub enum DancersAction {
    LoadFromGlobal,
    ReloadFromGlobal,
    ToggleDancerList,
    OpenDancerList,
    CloseDancerList,
    AddDancer,
    DeleteSelectedDancer,
    SelectDancer { index: usize },
    SelectRole { index: usize },
    UpdateDancerName { value: String },
    UpdateDancerShortcut { value: String },
    UpdateDancerColor { value: Color },
    UpdateDancerIcon { value: String },
    UpdateSwapFrom { index: usize },
    UpdateSwapTo { index: usize },
    RequestSwapDancers,
    ConfirmSwapDancers,
    ShowDialog { content_id: Option<String> },
    HideDialog,
    Cancel,
    SaveToGlobal,
}

impl DancersAction {
    #[must_use]
    pub const fn starts_user_trace_span(&self) -> bool {
        match self {
            Self::ToggleDancerList
            | Self::OpenDancerList
            | Self::CloseDancerList
            | Self::AddDancer
            | Self::DeleteSelectedDancer
            | Self::SelectDancer { .. }
            | Self::SelectRole { .. }
            | Self::UpdateDancerName { .. }
            | Self::UpdateDancerShortcut { .. }
            | Self::UpdateDancerColor { .. }
            | Self::UpdateDancerIcon { .. }
            | Self::UpdateSwapFrom { .. }
            | Self::UpdateSwapTo { .. }
            | Self::RequestSwapDancers
            | Self::ConfirmSwapDancers
            | Self::ShowDialog { .. }
            | Self::HideDialog
            | Self::Cancel
            | Self::SaveToGlobal => true,
            Self::LoadFromGlobal | Self::ReloadFromGlobal => false,
        }
    }

    #[must_use]
    pub const fn trace_source_component(&self) -> &'static str {
        match self {
            Self::ToggleDancerList
            | Self::OpenDancerList
            | Self::CloseDancerList
            | Self::AddDancer
            | Self::DeleteSelectedDancer
            | Self::SelectDancer { .. } => "dancers.pane",
            Self::SelectRole { .. }
            | Self::UpdateDancerName { .. }
            | Self::UpdateDancerShortcut { .. }
            | Self::UpdateDancerColor { .. }
            | Self::UpdateDancerIcon { .. }
            | Self::Cancel
            | Self::SaveToGlobal => "dancers.settings",
            Self::UpdateSwapFrom { .. }
            | Self::UpdateSwapTo { .. }
            | Self::RequestSwapDancers
            | Self::ConfirmSwapDancers
            | Self::ShowDialog { .. }
            | Self::HideDialog => "dancers.swap_dialog",
            Self::LoadFromGlobal | Self::ReloadFromGlobal => "dancers",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DancersAction;

    #[test]
    fn save_to_global_starts_user_trace_span() {
        let action = DancersAction::SaveToGlobal;

        assert!(action.starts_user_trace_span());
    }

    #[test]
    fn select_dancer_reports_pane_trace_source() {
        let action = DancersAction::SelectDancer { index: 1 };

        assert_eq!(action.trace_source_component(), "dancers.pane");
    }
}

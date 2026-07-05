use choreo_master_mobile_json::Color;

#[derive(Debug, Clone, PartialEq)]
pub enum DancerSettingsPageAction {
    ToggleDancerList,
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
    DismissDialog,
    ConfirmSwapDialog,
    CancelPage,
    SavePage,
}

impl DancerSettingsPageAction {
    #[must_use]
    pub const fn starts_user_trace_span(&self) -> bool {
        true
    }

    #[must_use]
    pub const fn trace_source_component(&self) -> &'static str {
        match self {
            Self::ToggleDancerList
            | Self::CloseDancerList
            | Self::AddDancer
            | Self::DeleteSelectedDancer
            | Self::SelectDancer { .. } => "dancer_settings_page.pane",
            Self::SelectRole { .. }
            | Self::UpdateDancerName { .. }
            | Self::UpdateDancerShortcut { .. }
            | Self::UpdateDancerColor { .. }
            | Self::UpdateDancerIcon { .. }
            | Self::CancelPage
            | Self::SavePage => "dancer_settings_page.form",
            Self::UpdateSwapFrom { .. }
            | Self::UpdateSwapTo { .. }
            | Self::RequestSwapDancers
            | Self::DismissDialog
            | Self::ConfirmSwapDialog => "dancer_settings_page.swap_dialog",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwapDialogAction {
    Cancel,
    Confirm,
}

impl SwapDialogAction {
    #[must_use]
    pub const fn starts_user_trace_span(self) -> bool {
        true
    }

    #[must_use]
    pub const fn trace_source_component(self) -> &'static str {
        "dancer_settings_page.swap_dialog"
    }
}

#[cfg(test)]
mod tests {
    use super::DancerSettingsPageAction;

    #[test]
    fn save_page_starts_user_trace_span() {
        let action = DancerSettingsPageAction::SavePage;

        assert!(action.starts_user_trace_span());
    }

    #[test]
    fn cancel_page_starts_user_trace_span() {
        let action = DancerSettingsPageAction::CancelPage;

        assert!(action.starts_user_trace_span());
    }

    #[test]
    fn swap_request_reports_swap_dialog_source() {
        let action = DancerSettingsPageAction::RequestSwapDancers;

        assert_eq!(
            action.trace_source_component(),
            "dancer_settings_page.swap_dialog"
        );
    }
}

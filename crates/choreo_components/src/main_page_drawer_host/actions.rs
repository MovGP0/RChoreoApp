#[derive(Debug, Clone, PartialEq)]
pub enum MainPageDrawerHostAction {
    Initialize,
    SetInlineLeft { inline: bool },
    SetLeftOpen { is_open: bool },
    SetRightOpen { is_open: bool },
    SetTopInset { top_inset: f32 },
    OverlayClicked,
}

impl MainPageDrawerHostAction {
    #[must_use]
    pub const fn starts_user_trace_span(&self) -> bool {
        match self {
            Self::OverlayClicked => true,
            Self::Initialize
            | Self::SetInlineLeft { .. }
            | Self::SetLeftOpen { .. }
            | Self::SetRightOpen { .. }
            | Self::SetTopInset { .. } => false,
        }
    }

    #[must_use]
    pub const fn trace_source_component(&self) -> &'static str {
        match self {
            Self::OverlayClicked => "main_page.drawer_overlay",
            Self::Initialize
            | Self::SetInlineLeft { .. }
            | Self::SetLeftOpen { .. }
            | Self::SetRightOpen { .. }
            | Self::SetTopInset { .. } => "main_page.drawer_host",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::MainPageDrawerHostAction;

    #[test]
    fn overlay_click_starts_user_trace_span() {
        let action = MainPageDrawerHostAction::OverlayClicked;

        assert!(action.starts_user_trace_span());
    }
}

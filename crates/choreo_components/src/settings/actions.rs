use std::collections::BTreeMap;

use crate::audio_player::AudioPlayerBackend;
use crate::material::styling::material_schemes::MaterialThemeVariant;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsAction {
    Initialize,
    NavigateBack,
    LoadFromPreferences { entries: BTreeMap<String, String> },
    Reload,
    UpdateUseSystemTheme { enabled: bool },
    UpdateIsDarkMode { enabled: bool },
    UpdateUsePrimaryColor { enabled: bool },
    UpdateUseSecondaryColor { enabled: bool },
    UpdateUseTertiaryColor { enabled: bool },
    UpdatePrimaryColorHex { value: String },
    UpdateSecondaryColorHex { value: String },
    UpdateTertiaryColorHex { value: String },
    UpdateMaterialThemeVariant { variant: MaterialThemeVariant },
    UpdateAudioPlayerBackend { backend: AudioPlayerBackend },
}

impl SettingsAction {
    #[must_use]
    pub const fn starts_user_trace_span(&self) -> bool {
        match self {
            Self::NavigateBack
            | Self::UpdateUseSystemTheme { .. }
            | Self::UpdateIsDarkMode { .. }
            | Self::UpdateUsePrimaryColor { .. }
            | Self::UpdateUseSecondaryColor { .. }
            | Self::UpdateUseTertiaryColor { .. }
            | Self::UpdatePrimaryColorHex { .. }
            | Self::UpdateSecondaryColorHex { .. }
            | Self::UpdateTertiaryColorHex { .. }
            | Self::UpdateMaterialThemeVariant { .. }
            | Self::UpdateAudioPlayerBackend { .. } => true,
            Self::Initialize | Self::LoadFromPreferences { .. } | Self::Reload => false,
        }
    }

    #[must_use]
    pub const fn trace_source_component(&self) -> &'static str {
        match self {
            Self::NavigateBack => "settings.navigation",
            Self::UpdateUseSystemTheme { .. }
            | Self::UpdateIsDarkMode { .. }
            | Self::UpdateMaterialThemeVariant { .. } => "settings.theme",
            Self::UpdateUsePrimaryColor { .. }
            | Self::UpdateUseSecondaryColor { .. }
            | Self::UpdateUseTertiaryColor { .. }
            | Self::UpdatePrimaryColorHex { .. }
            | Self::UpdateSecondaryColorHex { .. }
            | Self::UpdateTertiaryColorHex { .. } => "settings.color",
            Self::UpdateAudioPlayerBackend { .. } => "settings.audio",
            Self::Initialize | Self::LoadFromPreferences { .. } | Self::Reload => "settings",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SettingsAction;

    #[test]
    fn color_hex_update_reports_color_trace_source() {
        let action = SettingsAction::UpdatePrimaryColorHex {
            value: "#11223344".to_string(),
        };

        assert_eq!(action.trace_source_component(), "settings.color");
    }
}

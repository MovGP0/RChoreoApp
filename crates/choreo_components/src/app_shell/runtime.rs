use egui::Context;
use egui::Visuals;

use crate::choreo_main::ChoreoMainRuntime;
use crate::choreo_main::ChoreoMainRuntimeDependencies;
use crate::choreo_main::actions::ChoreoMainAction;
use crate::choreo_main::state::ChoreoMainState;
use crate::material::ThemeMode;
use crate::material::styling::material_palette::sync_material_theme;
use crate::material::styling::material_typography as typography;
use crate::observability::start_internal_span;
use crate::settings::system_theme::effective_theme_mode;

use super::effects::AppShellEffect;

pub struct AppShellRuntime {
    main_page_runtime: ChoreoMainRuntime,
}

impl AppShellRuntime {
    #[must_use]
    pub fn new(main_page_dependencies: ChoreoMainRuntimeDependencies) -> Self {
        Self {
            main_page_runtime: ChoreoMainRuntime::new(main_page_dependencies),
        }
    }

    pub fn apply_effects(&self, context: Option<&Context>, effects: Vec<AppShellEffect>) {
        for effect in effects {
            self.apply_effect(context, effect);
        }
    }

    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    pub(super) fn poll_documents(&self, context: &Context) {
        self.main_page_runtime.poll_documents(context);
    }

    pub fn tick_audio_runtime(&self) -> bool {
        self.main_page_runtime.tick_audio_runtime()
    }

    #[must_use]
    pub fn audio_runtime_is_active(&self) -> bool {
        self.main_page_runtime.audio_runtime_is_active()
    }

    #[must_use]
    pub fn snapshot_main_page_state(&self) -> ChoreoMainState {
        let state = self.main_page_runtime.state();
        state.borrow().clone()
    }

    pub fn apply_main_page_theme(&self, context: &Context, main_page_state: &ChoreoMainState) {
        let theme_mode = effective_theme_mode(&main_page_state.settings_state);
        sync_material_theme(&main_page_state.settings_state.material_scheme, theme_mode);
        context.set_visuals(if matches!(theme_mode, ThemeMode::Dark) {
            Visuals::dark()
        } else {
            Visuals::light()
        });
    }

    pub fn dispatch_main_page_actions(&self, actions: Vec<ChoreoMainAction>) {
        let action_count = actions.len();
        for (index, action) in actions.into_iter().enumerate() {
            let _span = action.starts_user_trace_span().then(|| {
                start_dispatch_span(DispatchTraceMetadata::ui_batch(
                    &action,
                    action_count,
                    index,
                ))
            });
            self.main_page_runtime.dispatch(action);
        }
    }

    fn apply_effect(&self, context: Option<&Context>, effect: AppShellEffect) {
        match effect {
            AppShellEffect::ApplyTypography => {
                let context = context.expect("typography effect requires an egui context");
                typography::apply_to_context(context);
            }
            AppShellEffect::InitializeMainPage => {
                let _span = start_dispatch_span(DispatchTraceMetadata::startup());
                self.main_page_runtime
                    .dispatch(ChoreoMainAction::Initialize);
            }
            AppShellEffect::RequestRepaint => {
                let context = context.expect("repaint effect requires an egui context");
                context.request_repaint();
            }
            AppShellEffect::RouteExternalFilePath { file_path } => {
                let mut span = start_dispatch_span(DispatchTraceMetadata::external_file());
                span.set_bool_attribute("choreo.action.has_file_path", !file_path.is_empty());
                self.main_page_runtime.route_external_file_path(&file_path);
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DispatchTraceMetadata {
    source: &'static str,
    action_type: String,
    batch_size: i64,
    batch_index: i64,
    startup: bool,
    external_file: bool,
}

impl DispatchTraceMetadata {
    fn ui_batch(action: &ChoreoMainAction, batch_size: usize, batch_index: usize) -> Self {
        Self {
            source: action.trace_source_component(),
            action_type: action.trace_action_type(),
            batch_size: saturating_usize_to_i64(batch_size),
            batch_index: saturating_usize_to_i64(batch_index),
            startup: false,
            external_file: false,
        }
    }

    fn startup() -> Self {
        Self {
            source: "app_shell",
            action_type: "app_shell.InitializeMainPage".to_string(),
            batch_size: 1,
            batch_index: 0,
            startup: true,
            external_file: false,
        }
    }

    fn external_file() -> Self {
        Self {
            source: "app_shell",
            action_type: "app_shell.RouteExternalFilePath".to_string(),
            batch_size: 1,
            batch_index: 0,
            startup: false,
            external_file: true,
        }
    }
}

fn start_dispatch_span(metadata: DispatchTraceMetadata) -> crate::observability::SpanGuard {
    let mut span = start_internal_span("choreo.app_shell.dispatch", None);
    span.set_string_attribute("choreo.ui.source", metadata.source.to_string());
    span.set_string_attribute("choreo.action.type", metadata.action_type);
    span.set_i64_attribute("choreo.action.batch_size", metadata.batch_size);
    span.set_i64_attribute("choreo.action.batch_index", metadata.batch_index);
    span.set_bool_attribute("choreo.action.startup", metadata.startup);
    span.set_bool_attribute("choreo.action.external_file", metadata.external_file);
    span
}

fn saturating_usize_to_i64(value: usize) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    use super::DispatchTraceMetadata;
    use crate::choreo_main::actions::ChoreoMainAction;
    use crate::floor::actions::FloorAction;
    use crate::settings::actions::SettingsAction;

    #[test]
    fn ui_batch_trace_metadata_records_action_source() {
        let action = ChoreoMainAction::SettingsAction(SettingsAction::UpdateUseSystemTheme {
            enabled: true,
        });

        let metadata = DispatchTraceMetadata::ui_batch(&action, 3, 1);

        assert_eq!(metadata.source, "settings.theme");
    }

    #[test]
    fn ui_batch_trace_metadata_records_batch_index() {
        let action = ChoreoMainAction::ResetFloorViewport;

        let metadata = DispatchTraceMetadata::ui_batch(&action, 3, 1);

        assert_eq!(metadata.batch_index, 1);
    }

    #[test]
    fn startup_trace_metadata_is_not_marked_as_external_file() {
        let metadata = DispatchTraceMetadata::startup();

        assert!(!metadata.external_file);
    }

    #[test]
    fn draw_floor_action_is_not_user_traceable() {
        let action = ChoreoMainAction::FloorAction(FloorAction::DrawFloor);

        assert!(!action.starts_user_trace_span());
    }
}

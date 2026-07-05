#![deny(warnings)]
#![deny(unsafe_code)]
#![deny(rust_2018_idioms)]
#![deny(unused_must_use)]
#![deny(unreachable_pub)]
#![deny(elided_lifetimes_in_paths)]
#![deny(clippy::all)]

#[cfg(all(feature = "otel", not(debug_assertions)))]
compile_error!(
    "otel is only supported in debug builds; release builds must not include OTEL tracing"
);

pub mod app_shell;
pub mod audio_player;
pub mod behavior;
pub mod choreo_info;
pub mod choreo_main;
pub mod choreography_settings;
pub mod color_picker;
pub mod dancer_settings_page;
pub mod dancers;
pub mod dancers_pane_view;
pub mod delete_scene_dialog;
pub mod floor;
pub mod global;
pub mod haptics;
pub mod i18n;
pub mod logging;
pub mod main_page;
pub mod main_page_drawer_host;
pub mod main_root_view;
pub mod nav_bar;
pub mod observability;
pub mod preferences;
pub mod scene_list_item;
pub mod scenes;
pub mod settings;
pub mod shell;
pub mod slider_with_ticks;
pub mod splash_screen;
pub mod splash_screen_host;
pub mod time;
pub mod timestamp_state_machine;

pub use app_shell::AppShellStore;
pub use material3 as material;

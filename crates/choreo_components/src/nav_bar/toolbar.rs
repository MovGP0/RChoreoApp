use egui::Align;
use egui::Align2;
use egui::Image;
use egui::Layout;
use egui::Rect;
use egui::Ui;
use egui::Vec2;
use egui::vec2;

use crate::material::components;
use crate::material::components::top_bar_icon::top_bar_icon_button_enabled;
use crate::material::icons::AssetIconKey;
use crate::material::icons::asset_icon_by_key;
use crate::material::styling::material_palette::material_palette_for_visuals;
use crate::material::styling::material_typography::TypographyRole;
use crate::material::styling::material_typography::font_id_for_role;
use crate::material::styling::material_typography::rich_text_for_role;

use super::state::InteractionMode;
use super::state::MODE_OPTIONS;
use super::translations::NavBarTranslations;
use super::translations::mode_text;

const GAP: f32 = 12.;
const ROW: f32 = 60.;
const ICON: f32 = 24.;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Picker {
    Mode,
    Open,
    Save,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action {
    Mode(InteractionMode),
    Settings,
    Reset,
    OpenChoreo,
    OpenArchive,
    Save,
    SaveAs(crate::choreo_main::actions::SaveFormat),
    OpenMusic,
    OpenFloor,
}

pub(super) fn mode_icon(mode: InteractionMode) -> AssetIconKey {
    match mode {
        InteractionMode::View => AssetIconKey::EyeOutline,
        InteractionMode::Move => AssetIconKey::ArrowAll,
        InteractionMode::RotateAroundCenter => AssetIconKey::RotateRight,
        InteractionMode::RotateAroundDancer => AssetIconKey::AccountSyncOutline,
        InteractionMode::Scale => AssetIconKey::ArrowExpandAll,
        InteractionMode::BodyOrientation => AssetIconKey::Human,
        InteractionMode::HeadPosition => AssetIconKey::HeadOutline,
        InteractionMode::MovementSpline => AssetIconKey::VectorBezier,
    }
}

fn icon(key: AssetIconKey) -> Image<'static> {
    let asset = asset_icon_by_key(key);
    Image::from_bytes(
        format!("bytes://toolbar/{}.svg", asset.name),
        asset.svg.as_bytes(),
    )
}

fn button(ui: &mut Ui, image: Image<'static>, label: &str, active: bool, enabled: bool) -> bool {
    let response = top_bar_icon_button_enabled(ui, image, active, enabled);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    response.on_hover_text(label).clicked()
}

// Both the main page and the standalone navigation bar lay out these controls right to left.
pub(crate) fn draw(
    ui: &mut Ui,
    strings: &NavBarTranslations,
    mode: InteractionMode,
    enabled: bool,
    settings_open: bool,
    current: Option<&str>,
) -> Option<Action> {
    use components::TopBarIcon;

    let id = ui.make_persistent_id("toolbar_picker");
    let mut picker = ui.data(|d| d.get_temp::<Picker>(id));
    if !enabled && picker == Some(Picker::Mode) {
        picker = None;
    }
    let mut action = None;
    if picker.is_none()
        && ui.memory(|m| m.top_modal_layer().is_none())
        && ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::S))
    {
        action = Some(Action::Save);
    }
    if button(
        ui,
        components::icon_image(TopBarIcon::Open),
        &strings.open_label,
        picker == Some(Picker::Open),
        true,
    ) {
        picker = Some(Picker::Open);
    }
    if button(
        ui,
        components::icon_image(TopBarIcon::Save),
        &strings.save_label,
        picker == Some(Picker::Save),
        true,
    ) {
        picker = Some(Picker::Save);
    }
    if button(
        ui,
        components::icon_image(TopBarIcon::Home),
        &strings.reset_floor_viewport_tooltip,
        false,
        true,
    ) {
        action = Some(Action::Reset);
    }
    if button(
        ui,
        components::icon_image(TopBarIcon::Settings),
        &strings.open_settings_tooltip,
        settings_open,
        true,
    ) {
        action = Some(Action::Settings);
    }
    let tooltip = format!("{} · {}", strings.mode_label, mode_text(strings, mode));
    if button(
        ui,
        icon(mode_icon(mode)),
        &tooltip,
        mode != InteractionMode::View || picker == Some(Picker::Mode),
        enabled,
    ) {
        picker = Some(Picker::Mode);
    }

    if let Some(kind) = picker {
        let palette = material_palette_for_visuals(ui.visuals());
        let frame = egui::Frame::popup(ui.style())
            .fill(palette.surface_container_high)
            .corner_radius(24)
            .stroke(egui::Stroke::NONE)
            .inner_margin(24);
        let modal = egui::Modal::new(id.with(kind as u8))
            .frame(frame)
            .backdrop_color(palette.overlay.background_modal)
            .show(ui.ctx(), |ui| choices(ui, kind, strings, mode, current));
        if modal.should_close() || modal.inner.is_some() {
            picker = None;
            ui.ctx().request_repaint();
        }
        action = modal.inner.filter(|choice| *choice != Action::Mode(mode));
    }
    ui.data_mut(|d| match picker {
        Some(kind) => {
            d.insert_temp(id, kind);
        }
        None => d.remove::<Picker>(id),
    });
    action
}

fn choices(
    ui: &mut Ui,
    kind: Picker,
    strings: &NavBarTranslations,
    mode: InteractionMode,
    current: Option<&str>,
) -> Option<Action> {
    let screen = ui.ctx().content_rect().size();
    let two_columns = kind == Picker::Mode && screen.x >= 588.;
    let width = if two_columns {
        516.
    } else {
        336_f32.min(screen.x - 72.).max(156.)
    };
    let title = match kind {
        Picker::Mode => &strings.mode_label,
        Picker::Open => &strings.open_label,
        Picker::Save => &strings.save_label,
    };
    ui.set_width(width);
    ui.spacing_mut().item_spacing = Vec2::splat(GAP);
    ui.horizontal(|ui| {
        ui.label(rich_text_for_role(title, TypographyRole::TitleLarge));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if button(ui, icon(AssetIconKey::Close), &strings.cancel, false, true) {
                ui.close();
            }
        });
    });

    let mut selected = None;
    let columns = if two_columns { 2 } else { 1 };
    let rows = match kind {
        Picker::Mode => MODE_OPTIONS.len().div_ceil(columns),
        Picker::Open => 4,
        Picker::Save => 2 + usize::from(current.is_some()),
    };
    let mut draw_rows = |ui: &mut Ui| {
        ui.set_width(width);
        ui.spacing_mut().item_spacing = Vec2::splat(GAP);
        match kind {
            Picker::Mode => {
                let cell = if two_columns {
                    (width - GAP) / 2.
                } else {
                    width
                };
                for row in MODE_OPTIONS.chunks(columns) {
                    ui.horizontal(|ui| {
                        for &option in row {
                            if tile(
                                ui,
                                cell,
                                mode_icon(option),
                                mode_text(strings, option),
                                "",
                                option == mode,
                            ) {
                                selected = Some(Action::Mode(option));
                            }
                        }
                    });
                }
            }
            Picker::Save => {
                use crate::choreo_main::actions::SaveFormat;
                if let Some(name) =
                    current.and_then(|s| std::path::Path::new(s).file_name()?.to_str())
                    && tile(ui, width, AssetIconKey::ContentSaveOutline, name, "", false)
                {
                    selected = Some(Action::Save);
                }
                ui.label(rich_text_for_role(
                    &strings.save_as,
                    TypographyRole::TitleMedium,
                ));
                for (key, label, ext, format) in [
                    (
                        AssetIconKey::FileDocumentOutline,
                        &strings.choreography,
                        ".choreo",
                        SaveFormat::Choreography,
                    ),
                    (
                        AssetIconKey::FolderZipOutline,
                        &strings.archive,
                        ".zip",
                        SaveFormat::Archive,
                    ),
                ] {
                    if tile(ui, width, key, label, ext, false) {
                        selected = Some(Action::SaveAs(format));
                    }
                }
            }
            Picker::Open => {
                for (key, label, extension, action) in [
                    (
                        AssetIconKey::FileDocumentOutline,
                        &strings.choreography,
                        ".choreo",
                        Action::OpenChoreo,
                    ),
                    (
                        AssetIconKey::FolderZipOutline,
                        &strings.archive,
                        ".zip",
                        Action::OpenArchive,
                    ),
                    (
                        AssetIconKey::FileMusicOutline,
                        &strings.music,
                        ".mp3",
                        Action::OpenMusic,
                    ),
                    (
                        AssetIconKey::FloorPlan,
                        &strings.floor_plan,
                        ".svg",
                        Action::OpenFloor,
                    ),
                ] {
                    if tile(ui, width, key, label, extension, false) {
                        selected = Some(action);
                    }
                }
            }
        }
    };
    let max_height = (screen.y - 132.).max(ROW);
    let heading = if kind == Picker::Save { 36. } else { 0. };
    if rows as f32 * (ROW + GAP) - GAP + heading <= max_height {
        draw_rows(ui);
    } else {
        components::MaterialScrollArea::vertical()
            .bounce_on_overscroll()
            .max_height(max_height)
            .show(ui, draw_rows);
    }
    selected
}

fn tile(
    ui: &mut Ui,
    width: f32,
    key: AssetIconKey,
    label: &str,
    extension: &str,
    checked: bool,
) -> bool {
    let palette = material_palette_for_visuals(ui.visuals());
    let (rect, response) = ui.allocate_exact_size(vec2(width, ROW), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, checked, label));
    let highlighted =
        response.hovered() || response.has_focus() || response.is_pointer_button_down_on();
    let (fill, text, accent) = if checked {
        (
            palette.secondary_container,
            palette.on_secondary_container,
            palette.on_secondary_container,
        )
    } else {
        let bg = if highlighted {
            palette.surface_container_highest
        } else {
            palette.surface
        };
        (bg, palette.on_surface, palette.primary)
    };
    ui.painter().rect_filled(rect, 12., fill);
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            12.,
            egui::Stroke::new(2., palette.primary),
            egui::StrokeKind::Inside,
        );
    }
    let paint = |key, center| {
        components::paint_icon(
            ui,
            &icon(key),
            Rect::from_center_size(center, Vec2::splat(ICON)),
            accent,
        )
    };
    paint(key, rect.left_center() + vec2(24., 0.));
    let mut right = rect.right() - GAP;
    if checked {
        paint(AssetIconKey::Check, rect.right_center() - vec2(24., 0.));
        right -= 36.;
    } else if !extension.is_empty() {
        let suffix = ui.painter().text(
            rect.right_center() - vec2(GAP, 0.),
            Align2::RIGHT_CENTER,
            extension,
            font_id_for_role(TypographyRole::BodyMedium),
            palette.on_surface_variant,
        );
        right = suffix.left() - GAP;
    }
    let start = rect.left_center() + vec2(48., 0.);
    let galley = ui.painter().layout(
        label.to_owned(),
        font_id_for_role(TypographyRole::LabelLarge),
        text,
        (right - start.x).max(GAP),
    );
    ui.painter()
        .with_clip_rect(rect)
        .galley(start - vec2(0., galley.size().y / 2.), galley, text);
    response.clicked()
}

#[cfg(test)]
mod translation_spec;

//! Barra de estado, atajos de teclado configurables (Fase 7) y propiedades de bloque.

use super::*;
use crate::i18n::t;
use crate::icons;
use egui::{Align, Key, KeyboardShortcut, Layout, Modifiers, RichText};

/// Registro de atajos de teclado (Fase 7): nombre de acción, modificadores por
/// defecto, tecla por defecto y clave i18n de su etiqueta. El usuario puede
/// reasignarlos (`App::shortcut_overrides`) desde el diálogo de preferencias.
/// (Función en vez de `const`: `Modifiers` no admite `|` en contexto const.)
pub(super) fn shortcut_defs() -> Vec<(&'static str, Modifiers, Key, &'static str)> {
    vec![
        // Atajos más específicos primero (con más modificadores) según docs de egui:
        // "match most specific shortcuts first, i.e. check for `Cmd-Shift-S` before `Cmd-S`"
        (
            "saveas",
            Modifiers::COMMAND | Modifiers::SHIFT,
            Key::S,
            "save_as",
        ),
        (
            "redo",
            Modifiers::COMMAND | Modifiers::SHIFT,
            Key::Z,
            "redo",
        ),
        (
            "outline",
            Modifiers::COMMAND | Modifiers::SHIFT,
            Key::O,
            "navigator",
        ),
        (
            "highlight",
            Modifiers::COMMAND | Modifiers::SHIFT,
            Key::H,
            "highlight",
        ),
        (
            "sup",
            Modifiers::COMMAND | Modifiers::SHIFT,
            Key::Period,
            "superscript",
        ),
        (
            "sub",
            Modifiers::COMMAND | Modifiers::SHIFT,
            Key::Comma,
            "subscript",
        ),
        (
            "copyfmt",
            Modifiers::COMMAND | Modifiers::SHIFT,
            Key::C,
            "copy_format",
        ),
        (
            "pastefmt",
            Modifiers::COMMAND | Modifiers::SHIFT,
            Key::V,
            "paste_format",
        ),
        (
            "clearfmt",
            Modifiers::COMMAND | Modifiers::SHIFT,
            Key::M,
            "clear_format",
        ),
        // Atajos menos específicos después (solo COMMAND)
        ("new", Modifiers::COMMAND, Key::N, "new"),
        ("open", Modifiers::COMMAND, Key::O, "open"),
        ("save", Modifiers::COMMAND, Key::S, "save"),
        ("undo", Modifiers::COMMAND, Key::Z, "undo"),
        ("replace", Modifiers::COMMAND, Key::H, "replace"),
        ("find", Modifiers::COMMAND, Key::F, "find"),
        ("bold", Modifiers::COMMAND, Key::B, "bold"),
        ("italic", Modifiers::COMMAND, Key::I, "italic"),
        ("underline", Modifiers::COMMAND, Key::U, "underline"),
        ("zoom_in", Modifiers::COMMAND, Key::Equals, "zoom_in"),
        ("zoom_out", Modifiers::COMMAND, Key::Minus, "zoom_out"),
        ("zoom_reset", Modifiers::COMMAND, Key::Num0, "zoom_reset"),
    ]
}

// ───────────── interfaz ─────────────

fn layout_label(p: LayoutPreset) -> &'static str {
    match p {
        LayoutPreset::Minimal => "Minimal",
        LayoutPreset::Balanced => "Balanced",
        LayoutPreset::ClassicRibbon => "Classic",
    }
}

pub(super) fn layout_icon(p: LayoutPreset) -> &'static str {
    match p {
        LayoutPreset::Minimal => icons::LAYOUT_MINIMAL,
        LayoutPreset::Balanced => icons::LAYOUT_BALANCED,
        LayoutPreset::ClassicRibbon => icons::LAYOUT_CLASSIC,
    }
}

pub(super) fn density_icon(d: UiDensity) -> &'static str {
    match d {
        UiDensity::Compact => icons::DENSITY_COMPACT,
        UiDensity::Balanced => icons::DENSITY_BALANCED,
        UiDensity::Comfortable => icons::DENSITY_RELAXED,
    }
}

fn density_label(l: Lang, d: UiDensity) -> &'static str {
    match d {
        UiDensity::Compact => t(l, "density_compact"),
        UiDensity::Balanced => t(l, "density_normal"),
        UiDensity::Comfortable => t(l, "density_relaxed"),
    }
}

impl App {
    /// Barra superior compacta: archivo, sidebar, distribución y tema.
    pub(super) fn top_bar(&mut self, ctx: &egui::Context) {
        let l = self.lang;
        egui::TopBottomPanel::top("top_bar")
            .exact_height(34.0)
            .frame(
                egui::Frame::new()
                    .fill(ctx.style().visuals.panel_fill)
                    .inner_margin(egui::Margin::symmetric(8, 3)),
            )
            .show(ctx, |ui| {
                // Doble clic en la barra vacía maximiza/restaura; arrastrar mueve la ventana.
                let bar = ui.interact(
                    ui.max_rect(),
                    egui::Id::new("top_bar_bg"),
                    egui::Sense::click_and_drag(),
                );
                if bar.double_clicked() {
                    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                } else if bar.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                ui.horizontal_centered(|ui| {
                    if ui
                        .small_button(icons::NEW)
                        .on_hover_text(t(l, "new"))
                        .clicked()
                    {
                        self.request(ctx, Deferred::New);
                    }
                    if ui
                        .small_button(icons::OPEN)
                        .on_hover_text(t(l, "open"))
                        .clicked()
                    {
                        self.request(ctx, Deferred::Open);
                    }
                    if ui
                        .small_button(icons::SAVE)
                        .on_hover_text(t(l, "save"))
                        .clicked()
                    {
                        self.save(false);
                    }
                    ui.separator();
                    if ui
                        .selectable_label(self.show_outline, icons::NAVIGATOR)
                        .on_hover_text(t(l, "navigator"))
                        .clicked()
                    {
                        self.show_outline = !self.show_outline;
                    }
                    ui.separator();
                    egui::ComboBox::from_id_salt("layout_preset")
                        .selected_text(icons::with_label(
                            layout_icon(self.layout),
                            layout_label(self.layout),
                        ))
                        .width(124.0)
                        .show_ui(ui, |ui| {
                            for p in [
                                LayoutPreset::Minimal,
                                LayoutPreset::Balanced,
                                LayoutPreset::ClassicRibbon,
                            ] {
                                ui.selectable_value(
                                    &mut self.layout,
                                    p,
                                    icons::with_label(layout_icon(p), layout_label(p)),
                                );
                            }
                        });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .small_button(icons::SETTINGS)
                            .on_hover_text(t(l, "settings_btn"))
                            .clicked()
                        {
                            self.show_shortcuts = true;
                        }
                        if ui
                            .small_button(icons::UPDATE)
                            .on_hover_text(t(l, "update_check"))
                            .clicked()
                        {
                            self.show_update_dialog = true;
                            self.start_update_check(ctx);
                        }
                        let (icon, tip) = match self.theme {
                            UiTheme::Dark => (icons::THEME_LIGHT, t(l, "theme_light")),
                            UiTheme::Light => (icons::THEME_DARK, t(l, "theme_dark")),
                        };
                        if ui.small_button(icon).on_hover_text(tip).clicked() {
                            self.theme = match self.theme {
                                UiTheme::Dark => UiTheme::Light,
                                UiTheme::Light => UiTheme::Dark,
                            };
                        }
                    });
                });
            });
    }
    /// Aplica un cambio de propiedades de bloque al bloque activo o a la selección
    /// multi-bloque (solo tipos que admiten alineación/sangría/interlineado/espaciado).
    fn update_block_props(&mut self, f: &dyn Fn(&mut Block)) {
        let mut idxs: Vec<usize> = vec![];
        if let Some(range) = self.doc_sel {
            if let Some(((i0, _), (i1, _))) = self.doc.range_parts(range.anchor, range.head) {
                if i0 < self.doc.blocks.len() && i1 < self.doc.blocks.len() && i0 <= i1 {
                    idxs.extend(i0..=i1);
                }
            }
        }
        if idxs.is_empty() {
            if let Some(i) = self.active_idx() {
                idxs.push(i);
            }
        }
        idxs.retain(|i| {
            self.doc
                .blocks
                .get(*i)
                .map(|b| b.supports_layout_props())
                .unwrap_or(false)
        });
        if idxs.is_empty() {
            return;
        }
        self.begin_change(true);
        for i in idxs {
            f(&mut self.doc.blocks[i]);
        }
    }

    pub(super) fn align_selection(&mut self, a: crate::model::Align) {
        self.update_block_props(&move |b| b.align = a);
    }

    pub(super) fn set_line_spacing_selection(&mut self, v: u8) {
        self.update_block_props(&move |b| b.line_spacing = v);
    }

    pub(super) fn set_space_after_selection(&mut self, v: u8) {
        self.update_block_props(&move |b| {
            b.space_after = v.min(72);
        });
    }

    /// Sangría: en listas cambia el nivel de anidación; en el resto, la sangría izquierda.
    pub(super) fn indent_selection(&mut self, d: i32) {
        if let Some(range) = self.doc_sel {
            if !range.collapsed() {
                self.update_block_props(&move |b| {
                    b.indent = (b.indent as i32 + d).clamp(0, 8) as u8;
                });
                return;
            }
        }
        let Some(i) = self.active_idx() else {
            return;
        };
        if self.doc.blocks[i].kind.is_list() {
            self.begin_change(true);
            let max = if i > 0 && self.doc.blocks[i - 1].kind.is_list() {
                self.doc.blocks[i - 1].level + 1
            } else {
                0
            };
            let b = &mut self.doc.blocks[i];
            b.level = (b.level as i32 + d).clamp(0, max as i32) as u8;
        } else {
            self.update_block_props(&move |b| {
                b.indent = (b.indent as i32 + d).clamp(0, 8) as u8;
            });
        }
    }

    /// Atajos por defecto de una acción (o el que haya reasignado el usuario).
    pub(super) fn shortcut_of(&self, name: &str) -> (Modifiers, Key) {
        if let Some((m, k)) = self.shortcut_overrides.get(name) {
            return (*m, *k);
        }
        shortcut_defs()
            .iter()
            .find(|(n, _, _, _)| *n == name)
            .map(|(_, m, k, _)| (*m, *k))
            .unwrap_or((Modifiers::NONE, Key::A))
    }

    pub(super) fn shortcuts(&mut self, ctx: &egui::Context) {
        // Captura de tecla para el diálogo de preferencias (Fase 7):
        // consume la primera tecla pulsada y la asigna a la acción en captura.
        if let Some(action) = self.shortcut_capture {
            let mut captured: Option<(Modifiers, Key)> = None;
            ctx.input_mut(|i| {
                i.events.retain(|e| match e {
                    egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } => {
                        captured = Some((*modifiers, *key));
                        false
                    }
                    _ => true,
                });
            });
            match captured {
                Some((_m, Key::Escape)) => self.shortcut_capture = None,
                Some((m, k)) => {
                    self.shortcut_overrides.insert(action, (m, k));
                    self.shortcut_capture = None;
                }
                None => {}
            }
            return;
        }
        let mut pressed: Vec<&'static str> = vec![];
        for (name, dm, dk, _) in shortcut_defs() {
            let (m, k) = self
                .shortcut_overrides
                .get(name)
                .copied()
                .unwrap_or((dm, dk));
            let consumed = ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(m, k)));
            if consumed {
                pressed.push(name);
            }
        }
        for name in pressed {
            match name {
                "saveas" => {
                    self.save(true);
                }
                "save" => {
                    self.save(false);
                }
                "new" => self.request(ctx, Deferred::New),
                "open" => self.request(ctx, Deferred::Open),
                "undo" if !self.source_mode => self.do_undo(),
                "redo" if !self.source_mode => self.do_redo(),
                "bold" if !self.source_mode => self.toggle(|f| f.bold, |f, v| f.bold = v),
                "italic" if !self.source_mode => self.toggle(|f| f.italic, |f, v| f.italic = v),
                "underline" if !self.source_mode => {
                    self.toggle(|f| f.underline, |f, v| f.underline = v)
                }
                "highlight" if !self.source_mode => {
                    self.toggle(|f| f.highlight, |f, v| f.highlight = v)
                }
                "sup" if !self.source_mode => self.toggle(
                    |f| f.sup,
                    |f, v| {
                        f.sup = v;
                        if v {
                            f.sub = false;
                        }
                    },
                ),
                "sub" if !self.source_mode => self.toggle(
                    |f| f.sub,
                    |f, v| {
                        f.sub = v;
                        if v {
                            f.sup = false;
                        }
                    },
                ),
                "copyfmt" if !self.source_mode => self.copy_format(),
                "pastefmt" if !self.source_mode => self.paste_format(),
                "clearfmt" if !self.source_mode => self.clear_format(),
                "find" if !self.source_mode => self.open_find(),
                "replace" if !self.source_mode => self.open_find(),
                "outline" => self.show_outline = !self.show_outline,
                "zoom_in" => self.zoom_step(1.1),
                "zoom_out" => self.zoom_step(1.0 / 1.1),
                "zoom_reset" => self.zoom = 1.0,
                _ => {}
            }
        }
    }

    pub(super) fn status_bar(&mut self, ctx: &egui::Context) {
        let l = self.lang;
        let words: usize = self
            .doc
            .blocks
            .iter()
            .map(|b| b.text.split_whitespace().count())
            .sum();
        let chars: usize = self.doc.blocks.iter().map(|b| b.styles.len()).sum();
        let lines: usize = self
            .doc
            .blocks
            .iter()
            .map(|b| b.text.lines().count().max(1))
            .sum();
        let (pw, ph) = self.doc.settings.page_mm();
        let _ = pw;
        let page_px = (ph - 2.0 * self.doc.settings.margin_mm).max(10.0) * 96.0 / 25.4 * self.zoom;
        let pages = if self.doc.settings.mode == ViewMode::Page {
            ((self.content_h / page_px).ceil() as usize).max(1)
        } else {
            0
        };
        let autosave = if self.last_autosave > 0.0 {
            format!("{} {}", icons::SAVE, t(l, "saved"))
        } else {
            format!("{} —", icons::SAVE)
        };
        egui::TopBottomPanel::bottom("status")
            .frame(
                egui::Frame::new().inner_margin(egui::Margin::symmetric(8, 2)),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.spacing_mut().interact_size.y = 18.0;
                ui.horizontal(|ui| {
                    ui.label(format!(
                        "{words} {} · {chars} {} · ¶ {lines}",
                        t(l, "words"),
                        t(l, "chars")
                    ));
                    if pages > 0 {
                        ui.label(format!("· ≈{pages} {}", t(l, "pages")));
                    }
                    ui.label(format!(
                        "· {} {}",
                        self.doc.settings.page.name(),
                        if self.doc.settings.landscape {
                            t(l, "landscape")
                        } else {
                            t(l, "portrait")
                        }
                    ));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let mut density = self.density;
                        egui::ComboBox::from_id_salt("status_density")
                            .selected_text(icons::with_label(
                                density_icon(density),
                                density_label(l, density),
                            ))
                            .width(132.0)
                            .show_ui(ui, |ui| {
                                for d in [
                                    UiDensity::Compact,
                                    UiDensity::Balanced,
                                    UiDensity::Comfortable,
                                ] {
                                    ui.selectable_value(
                                        &mut density,
                                        d,
                                        icons::with_label(density_icon(d), density_label(l, d)),
                                    );
                                }
                            });
                        self.density = density;
                        ui.label(RichText::new(autosave).weak());
                        ui.add(
                            egui::Slider::new(&mut self.zoom, 0.5..=2.5)
                                .text(t(l, "zoom"))
                                .show_value(true)
                                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
                        );
                        // Botones de zoom (Fase 7), equivalentes a los atajos Ctrl+= / Ctrl+- / Ctrl+0.
                        if ui
                            .button(icons::ZOOM_IN)
                            .on_hover_text(t(l, "zoom_in"))
                            .clicked()
                        {
                            self.zoom_step(1.1);
                        }
                        if ui
                            .button(icons::with_label(icons::ZOOM_RESET, "100%"))
                            .on_hover_text(t(l, "zoom_reset"))
                            .clicked()
                        {
                            self.zoom = 1.0;
                        }
                        if ui
                            .button(icons::ZOOM_OUT)
                            .on_hover_text(t(l, "zoom_out"))
                            .clicked()
                        {
                            self.zoom_step(1.0 / 1.1);
                        }
                        if !self.status.is_empty() {
                            ui.label(RichText::new(&self.status).weak());
                        } else {
                            ui.label(RichText::new(t(l, "about_hint")).weak());
                        }
                    });
                });
            });
    }
}

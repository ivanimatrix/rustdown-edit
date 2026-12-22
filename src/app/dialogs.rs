//! Diálogos: configuración de página, enlace, insertar tabla y confirmación.

use super::*;
use crate::i18n::t;
use crate::icons;
use crate::model::*;
use crate::ui::theme::ThemePalette;
use egui::{Color32, Key, RichText, TextEdit};

/// Pestaña activa del diálogo de preferencias.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum SettingsTab {
    #[default]
    Shortcuts,
    Appearance,
}

/// Marco común de todos los modales con tokens semánticos.
fn modal_frame(mode: UiTheme) -> egui::Frame {
    let p = ThemePalette::for_mode(mode);
    egui::Frame::new()
        .fill(p.bg_surface)
        .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
        .corner_radius(egui::CornerRadius::same(6))
        .inner_margin(egui::Margin::same(14))
}

fn primary_button(ui: &mut egui::Ui, p: &ThemePalette, text: &str) -> bool {
    ui.add(egui::Button::new(RichText::new(text).color(Color32::WHITE)).fill(p.accent))
        .clicked()
}

fn danger_button(ui: &mut egui::Ui, p: &ThemePalette, text: &str) -> bool {
    ui.add(
        egui::Button::new(RichText::new(text).color(p.danger)).fill(Color32::TRANSPARENT),
    )
    .clicked()
}

/// Panel de Apariencia: tema, densidad y distribución en caliente.
fn appearance_ui(
    ui: &mut egui::Ui,
    theme: &mut UiTheme,
    density: &mut UiDensity,
    layout: &mut LayoutPreset,
    l: Lang,
) -> bool {
    let old_theme = *theme;
    let old_density = *density;
    let old_layout = *layout;

    ui.label(RichText::new(t(l, "theme")).strong());
    ui.horizontal(|ui| {
        ui.radio_value(
            theme,
            UiTheme::Dark,
            icons::with_label(icons::THEME_DARK, t(l, "theme_dark")),
        );
        ui.radio_value(
            theme,
            UiTheme::Light,
            icons::with_label(icons::THEME_LIGHT, t(l, "theme_light")),
        );
    });
    ui.add_space(10.0);

    ui.label(RichText::new(t(l, "density")).strong());
    ui.horizontal(|ui| {
        for d in [
            UiDensity::Compact,
            UiDensity::Balanced,
            UiDensity::Comfortable,
        ] {
            let label = match d {
                UiDensity::Compact => t(l, "density_compact"),
                UiDensity::Balanced => t(l, "density_normal"),
                UiDensity::Comfortable => t(l, "density_relaxed"),
            };
            ui.radio_value(
                density,
                d,
                icons::with_label(super::chrome::density_icon(d), label),
            );
        }
    });
    ui.add_space(10.0);

    ui.label(RichText::new("Distribución").strong());
    ui.horizontal(|ui| {
        for p in [
            LayoutPreset::Minimal,
            LayoutPreset::Balanced,
            LayoutPreset::ClassicRibbon,
        ] {
            let label = match p {
                LayoutPreset::Minimal => "Minimal",
                LayoutPreset::Balanced => "Balanced",
                LayoutPreset::ClassicRibbon => "Classic",
            };
            ui.radio_value(
                layout,
                p,
                icons::with_label(super::chrome::layout_icon(p), label),
            );
        }
    });
    ui.add_space(10.0);

    // Vista previa de la paleta semántica activa.
    let p = ThemePalette::for_mode(*theme);
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width().min(400.0), 62.0),
        egui::Sense::hover(),
    );
    let painter = ui.painter();
    painter.rect(
        rect,
        6.0,
        p.bg_canvas,
        egui::Stroke::new(1.0_f32, p.border_subtle),
        egui::StrokeKind::Inside,
    );
    let inner = rect.shrink(8.0);
    painter.rect(
        inner,
        4.0,
        p.bg_panel,
        egui::Stroke::NONE,
        egui::StrokeKind::Inside,
    );
    let sw = egui::vec2(18.0, 18.0);
    let mut x = inner.left() + 8.0;
    let y = inner.center().y - sw.y / 2.0;
    for c in [
        p.bg_surface,
        p.border_subtle,
        p.text_primary,
        p.text_muted,
        p.accent,
        p.accent_hover,
        p.danger,
    ] {
        let r = egui::Rect::from_min_size(egui::pos2(x, y), sw);
        painter.rect_filled(r, 3.0, c);
        painter.rect_stroke(
            r,
            3.0,
            egui::Stroke::new(1.0_f32, p.border_subtle),
            egui::StrokeKind::Inside,
        );
        x += sw.x + 6.0;
    }
    if x < inner.right() - 24.0 {
        painter.text(
            egui::pos2(x + 2.0, inner.center().y),
            egui::Align2::LEFT_CENTER,
            "Aa",
            egui::FontId::proportional(16.0),
            p.text_primary,
        );
    }

    *theme != old_theme || *density != old_density || *layout != old_layout
}

impl App {
    pub(super) fn dialogs(&mut self, ctx: &egui::Context) {
        let l = self.lang;
        // Configuración de página
        if self.show_page_setup {
            let mut open = true;
            let mut st = self.doc.settings.clone();
            let mut edit_header = false;
            let mut edit_footer = false;
            let mut remove_header = false;
            let mut remove_footer = false;
            egui::Window::new(t(l, "page_setup"))
                .frame(modal_frame(self.theme))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    egui::Grid::new("pgs")
                        .num_columns(2)
                        .spacing([12.0, 8.0])
                        .show(ui, |ui| {
                            ui.label("");
                            ui.horizontal(|ui| {
                                ui.radio_value(
                                    &mut st.mode,
                                    ViewMode::Page,
                                    icons::with_label(icons::PAGE, t(l, "mode_page")),
                                );
                                ui.radio_value(
                                    &mut st.mode,
                                    ViewMode::Web,
                                    icons::with_label(icons::WEB, t(l, "mode_web")),
                                );
                            });
                            ui.end_row();
                            ui.label(t(l, "paper"));
                            egui::ComboBox::from_id_salt("paper")
                                .selected_text(st.page.name())
                                .show_ui(ui, |ui| {
                                    for p in PageSize::ALL {
                                        ui.selectable_value(&mut st.page, p, p.name());
                                    }
                                });
                            ui.end_row();
                            ui.label("");
                            ui.horizontal(|ui| {
                                ui.radio_value(
                                    &mut st.landscape,
                                    false,
                                    icons::with_label(icons::PORTRAIT, t(l, "portrait")),
                                );
                                ui.radio_value(
                                    &mut st.landscape,
                                    true,
                                    icons::with_label(icons::LANDSCAPE, t(l, "landscape")),
                                );
                            });
                            ui.end_row();
                            ui.label(t(l, "margins"));
                            ui.add(egui::Slider::new(&mut st.margin_mm, 0.0..=60.0));
                            ui.end_row();
                            ui.label(t(l, "doc_font"));
                            egui::ComboBox::from_id_salt("docfont")
                                .selected_text(if st.font.is_empty() {
                                    t(l, "default").to_string()
                                } else {
                                    st.font.clone()
                                })
                                .width(200.0)
                                .show_ui(ui, |ui| {
                                    egui::ScrollArea::vertical()
                                        .max_height(300.0)
                                        .show(ui, |ui| {
                                            ui.selectable_value(
                                                &mut st.font,
                                                String::new(),
                                                t(l, "default"),
                                            );
                                            for f in &self.fm.sys.families {
                                                ui.selectable_value(&mut st.font, f.clone(), f);
                                            }
                                        });
                                });
                            ui.end_row();
                            ui.label(t(l, "doc_size"));
                            #[cfg_attr(not(test), allow(unused_variables))]
                            let dr = ui.add(
                                egui::DragValue::new(&mut st.size)
                                    .range(6.0..=48.0)
                                    .speed(0.1),
                            );
                            #[cfg(test)]
                            {
                                self.dbg_dialog_size_rect = Some(dr.rect);
                            }
                            ui.end_row();
                            ui.label(t(l, "doc_lang"));
                            ui.add(TextEdit::singleline(&mut st.lang).desired_width(60.0));
                            ui.end_row();
                            ui.checkbox(&mut st.numbering, t(l, "numbering"));
                            ui.end_row();
                            ui.label(t(l, "header"));
                            ui.horizontal(|ui| {
                                if ui
                                    .button(icons::with_label(icons::EDIT, t(l, "edit_header")))
                                    .clicked()
                                {
                                    edit_header = true;
                                }
                                if self.doc.has_rich_header()
                                    || !self.doc.settings.header.trim().is_empty()
                                {
                                    if ui
                                        .small_button(icons::CLOSE)
                                        .on_hover_text(t(l, "remove_header"))
                                        .clicked()
                                    {
                                        remove_header = true;
                                    }
                                }
                            });
                            ui.end_row();
                            ui.label(t(l, "footer"));
                            ui.horizontal(|ui| {
                                if ui
                                    .button(icons::with_label(icons::EDIT, t(l, "edit_footer")))
                                    .clicked()
                                {
                                    edit_footer = true;
                                }
                                if self.doc.has_rich_footer()
                                    || !self.doc.settings.footer.trim().is_empty()
                                {
                                    if ui
                                        .small_button(icons::CLOSE)
                                        .on_hover_text(t(l, "remove_footer"))
                                        .clicked()
                                    {
                                        remove_footer = true;
                                    }
                                }
                            });
                            ui.end_row();
                            ui.label(t(l, "skip_pages"));
                            ui.add(
                                egui::DragValue::new(&mut st.skip_pages)
                                    .range(0..=999)
                                    .speed(1),
                            )
                            .on_hover_text(t(l, "hf_hint"));
                            ui.end_row();
                        });
                    ui.add_space(4.0);
                    ui.label(RichText::new(t(l, "header_hint")).weak().small());
                });
            if st.page != self.doc.settings.page
                || st.landscape != self.doc.settings.landscape
                || st.margin_mm != self.doc.settings.margin_mm
                || st.mode != self.doc.settings.mode
                || st.font != self.doc.settings.font
                || st.size != self.doc.settings.size
                || st.lang != self.doc.settings.lang
                || st.numbering != self.doc.settings.numbering
                || st.skip_pages != self.doc.settings.skip_pages
            {
                self.begin_change(false);
                self.doc.settings = st;
            }
            self.show_page_setup = open;
            if edit_header {
                self.show_page_setup = false;
                self.edit_header();
            }
            if edit_footer {
                self.show_page_setup = false;
                self.edit_footer();
            }
            if remove_header {
                self.remove_zone(Zone::Header);
            }
            if remove_footer {
                self.remove_zone(Zone::Footer);
            }
        }
        // Enlace
        if let Some(mut url) = self.link_dialog.take() {
            let mut keep = true;
            let mut apply = false;
            let mut remove = false;
            let palette = ThemePalette::for_mode(self.theme);
            egui::Window::new(t(l, "link"))
                .frame(modal_frame(self.theme))
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label(t(l, "link_url"));
                    let r = ui.add(
                        TextEdit::singleline(&mut url)
                            .desired_width(320.0)
                            .hint_text("https://"),
                    );
                    if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        apply = true;
                    }
                    ui.horizontal(|ui| {
                        if ui
                            .button(icons::with_label(icons::APPLY, t(l, "apply")))
                            .clicked()
                        {
                            apply = true;
                        }
                        if danger_button(
                            ui,
                            &palette,
                            &icons::with_label(icons::REMOVE_LINK, t(l, "remove_link")),
                        ) {
                            remove = true;
                        }
                        if ui
                            .button(icons::with_label(icons::CANCEL, t(l, "cancel")))
                            .clicked()
                        {
                            keep = false;
                        }
                    });
                });
            if apply && !url.trim().is_empty() {
                let u = url.trim().to_string();
                let id = self.doc.link_id(&u);
                let (lo, hi) = (self.sel.0.min(self.sel.1), self.sel.0.max(self.sel.1));
                if lo == hi {
                    if let Some(i) = self.active_idx() {
                        self.begin_change(true);
                        let f = Fmt {
                            link: id,
                            ..Default::default()
                        };
                        insert_at(&mut self.doc.blocks[i], lo, &u, f);
                    }
                } else {
                    self.apply_fmt(&move |f| f.link = id);
                }
                keep = false;
            }
            if remove {
                self.apply_fmt(&|f| f.link = 0);
                keep = false;
            }
            if keep {
                self.link_dialog = Some(url);
            } else {
                self.refocus_active();
            }
        }
        // Insertar tabla
        if let Some((mut rows, mut cols)) = self.table_dialog {
            let mut choice = 0u8;
            egui::Window::new(t(l, "insert_table"))
                .frame(modal_frame(self.theme))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    egui::Grid::new("tbl_dlg")
                        .num_columns(2)
                        .spacing([12.0, 8.0])
                        .show(ui, |ui| {
                            ui.label(t(l, "rows"));
                            ui.add(egui::DragValue::new(&mut rows).range(1..=100));
                            ui.end_row();
                            ui.label(t(l, "cols"));
                            ui.add(egui::DragValue::new(&mut cols).range(1..=20));
                            ui.end_row();
                        });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui
                            .button(icons::with_label(icons::INSERT, t(l, "insert")))
                            .clicked()
                        {
                            choice = 1;
                        }
                        if ui
                            .button(icons::with_label(icons::CANCEL, t(l, "cancel")))
                            .clicked()
                        {
                            choice = 2;
                        }
                    });
                });
            match choice {
                1 => {
                    let mut b = Block::new(Kind::Table);
                    let td = TableData::new(rows, cols);
                    let first = td.rows[0][0].uid;
                    b.table = Some(td);
                    let buid = b.uid;
                    self.insert_after_active(b);
                    self.focus_cell = Some(first);
                    self.active_cell = Some((buid, 0, 0));
                    self.table_dialog = None;
                }
                2 => self.table_dialog = None,
                _ => self.table_dialog = Some((rows, cols)),
            }
        }
        // Buscar y reemplazar
        if self.show_find {
            let l = self.lang;
            let mut open = true;
            let mut do_prev = false;
            let mut do_next = false;
            let mut do_replace = false;
            let mut do_all = false;
            let status = self.status.clone();
            egui::Window::new(t(l, "find_replace"))
                .frame(modal_frame(self.theme))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    egui::Grid::new("find_grid")
                        .num_columns(2)
                        .spacing([8.0, 6.0])
                        .show(ui, |ui| {
                            ui.label(t(l, "find"));
                            ui.add(TextEdit::singleline(&mut self.find_query).desired_width(220.0));
                            ui.end_row();
                            ui.label(t(l, "replace"));
                            ui.add(
                                TextEdit::singleline(&mut self.replace_query).desired_width(220.0),
                            );
                            ui.end_row();
                        });
                    ui.checkbox(&mut self.find_case, t(l, "match_case"));
                    ui.add_space(4.0);
                    ui.checkbox(&mut self.find_regex, t(l, "regex_mode"));
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if ui
                            .button(icons::with_label(icons::FIND_PREV, t(l, "find_prev")))
                            .clicked()
                        {
                            do_prev = true;
                        }
                        if ui
                            .button(icons::with_label(icons::FIND_NEXT, t(l, "find_next")))
                            .clicked()
                        {
                            do_next = true;
                        }
                        if ui
                            .button(icons::with_label(icons::REPLACE, t(l, "replace")))
                            .clicked()
                        {
                            do_replace = true;
                        }
                        if ui
                            .button(icons::with_label(icons::REPLACE_ALL, t(l, "replace_all")))
                            .clicked()
                        {
                            do_all = true;
                        }
                    });
                    if !status.is_empty() {
                        ui.add_space(2.0);
                        ui.label(egui::RichText::new(status).weak());
                    }
                });
            if !open {
                self.show_find = false;
            }
            if do_prev {
                self.find_next(true);
            }
            if do_next {
                self.find_next(false);
            }
            if do_replace {
                self.replace_current();
            }
            if do_all {
                self.replace_all();
            }
        }
        // Cambios sin guardar
        if let Some(d) = self.confirm {
            let mut choice: Option<u8> = None;
            let palette = ThemePalette::for_mode(self.theme);
            egui::Window::new(t(l, "unsaved_title"))
                .frame(modal_frame(self.theme))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(t(l, "unsaved_msg"));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if primary_button(
                            ui,
                            &palette,
                            &icons::with_label(icons::SAVE, t(l, "save")),
                        ) {
                            choice = Some(0);
                        }
                        if danger_button(
                            ui,
                            &palette,
                            &icons::with_label(icons::DISCARD, t(l, "discard")),
                        ) {
                            choice = Some(1);
                        }
                        if ui
                            .button(icons::with_label(icons::CANCEL, t(l, "cancel")))
                            .clicked()
                        {
                            choice = Some(2);
                        }
                    });
                });
            match choice {
                Some(0) => {
                    if self.save(false) {
                        self.confirm = None;
                        self.proceed(ctx, d);
                    }
                }
                Some(1) => {
                    self.confirm = None;
                    self.discard_changes();
                    self.proceed(ctx, d);
                }
                Some(_) => self.confirm = None,
                None => {}
            }
        }
        // Edición de imagen
        if let Some(idx) = self.image_edit_dialog {
            if let Some(block) = self.doc.blocks.get(idx) {
                if block.kind != Kind::Image {
                    self.image_edit_dialog = None;
                } else if let Some(im) = &block.image {
                    let mut src = im.src.clone();
                    let mut alt = im.alt.clone();
                    let mut caption = im.caption.clone();
                    let mut scale = im.scale as f32;
                    let mut width_mm = im.width_mm;
                    let mut height_mm = im.height_mm;
                    let mut align = im.align;
                    let mut open = true;
                    egui::Window::new(t(l, "edit_image"))
                        .frame(modal_frame(self.theme))
                        .open(&mut open)
                        .collapsible(false)
                        .resizable(false)
                        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                        .show(ctx, |ui| {
                            ui.label(t(l, "image_source"));
                            ui.add(TextEdit::singleline(&mut src).desired_width(250.0));
                            ui.add_space(6.0);
                            ui.label(t(l, "image_alt"));
                            ui.add(TextEdit::singleline(&mut alt).desired_width(250.0));
                            ui.add_space(6.0);
                            ui.label(t(l, "image_caption"));
                            ui.add(TextEdit::singleline(&mut caption).desired_width(250.0));
                            ui.add_space(6.0);
                            ui.label(t(l, "image_scale"));
                            ui.add(egui::Slider::new(&mut scale, 5.0..=200.0).text("%"));
                            ui.add_space(6.0);
                            ui.label(t(l, "image_width"));
                            ui.add(egui::DragValue::new(&mut width_mm).range(0.0..=1000.0));
                            ui.add_space(6.0);
                            ui.label(t(l, "image_height"));
                            ui.add(egui::DragValue::new(&mut height_mm).range(0.0..=1000.0));
                            ui.add_space(6.0);
                            ui.label(t(l, "image_align"));
                            egui::ComboBox::from_id_salt("image_align")
                                .selected_text(icons::with_label(
                                    match align {
                                        crate::model::Align::Left => icons::ALIGN_LEFT,
                                        crate::model::Align::Center => icons::ALIGN_CENTER,
                                        crate::model::Align::Right => icons::ALIGN_RIGHT,
                                    },
                                    match align {
                                        crate::model::Align::Left => t(l, "align_left"),
                                        crate::model::Align::Center => t(l, "align_center"),
                                        crate::model::Align::Right => t(l, "align_right"),
                                    },
                                ))
                                .show_ui(ui, |ui| {
                                    for a in [
                                        crate::model::Align::Left,
                                        crate::model::Align::Center,
                                        crate::model::Align::Right,
                                    ] {
                                        let (icon, label) = match a {
                                            crate::model::Align::Left => {
                                                (icons::ALIGN_LEFT, t(l, "align_left"))
                                            }
                                            crate::model::Align::Center => {
                                                (icons::ALIGN_CENTER, t(l, "align_center"))
                                            }
                                            crate::model::Align::Right => {
                                                (icons::ALIGN_RIGHT, t(l, "align_right"))
                                            }
                                        };
                                        if ui
                                            .selectable_label(
                                                align == a,
                                                icons::with_label(icon, label),
                                            )
                                            .clicked()
                                        {
                                            align = a;
                                            ui.close_menu();
                                        }
                                    }
                                });
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                if ui
                                    .button(icons::with_label(icons::APPLY, t(l, "apply")))
                                    .clicked()
                                {
                                    self.begin_change(true);
                                    if let Some(b) = self.doc.blocks.get_mut(idx) {
                                        if let Some(img) = b.image.as_mut() {
                                            img.src = src;
                                            img.alt = alt;
                                            img.caption = caption;
                                            img.scale = scale.clamp(5.0, 200.0) as u8;
                                            img.width_mm = width_mm;
                                            img.height_mm = height_mm;
                                            img.align = align;
                                        }
                                    }
                                    self.image_edit_dialog = None;
                                }
                                if ui
                                    .button(icons::with_label(icons::CANCEL, t(l, "cancel")))
                                    .clicked()
                                {
                                    self.image_edit_dialog = None;
                                }
                            });
                        });
                    if !open {
                        self.image_edit_dialog = None;
                    }
                } else {
                    self.image_edit_dialog = None;
                }
            } else {
                self.image_edit_dialog = None;
            }
        }
        // Edición de leyenda de tabla
        if let Some(buid) = self.table_caption_dialog.take() {
            let mut caption = self
                .doc
                .blocks
                .iter()
                .find(|b| b.uid == buid)
                .and_then(|b| b.table.as_ref())
                .map(|t| t.caption.clone())
                .unwrap_or_default();
            let mut open = true;
            egui::Window::new(t(l, "table_caption"))
                .frame(modal_frame(self.theme))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(t(l, "table_caption"));
                    ui.add(TextEdit::singleline(&mut caption).desired_width(250.0));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui
                            .button(icons::with_label(icons::APPLY, t(l, "apply")))
                            .clicked()
                        {
                            self.begin_change(true);
                            if let Some(b) = self.doc.blocks.iter_mut().find(|blk| blk.uid == buid)
                            {
                                if let Some(tb) = b.table.as_mut() {
                                    tb.caption = caption.clone();
                                }
                            }
                            self.table_caption_dialog = None;
                        }
                        if ui
                            .button(icons::with_label(icons::CANCEL, t(l, "cancel")))
                            .clicked()
                        {
                            self.table_caption_dialog = None;
                        }
                    });
                });
            if !open {
                self.table_caption_dialog = None;
            }
        }
        // Edición de estilos reutilizables
        if let Some(idx) = self.edit_style_dialog.take() {
            if let Some(ns) = self.doc.styles_library.get(idx) {
                let current_name = ns.name.clone();
                let current_fmt = ns.fmt.clone();
                let mut name = current_name;
                let mut fmt = current_fmt;
                let mut open = true;
                let idx_clone = idx;
                let _styles_len = self.doc.styles_library.len();
                egui::Window::new(t(l, "edit_named_style"))
                    .frame(modal_frame(self.theme))
                    .open(&mut open)
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.label(t(l, "style_name"));
                        ui.add(TextEdit::singleline(&mut name).desired_width(200.0));
                        ui.add_space(6.0);
                        egui::Grid::new("style_fmt_grid")
                            .num_columns(2)
                            .show(ui, |ui| {
                                ui.label(t(l, "bold"));
                                ui.checkbox(&mut fmt.bold, "");
                                ui.label(t(l, "italic"));
                                ui.checkbox(&mut fmt.italic, "");
                                ui.label(t(l, "underline"));
                                ui.checkbox(&mut fmt.underline, "");
                                ui.label(t(l, "strike"));
                                ui.checkbox(&mut fmt.strike, "");
                                ui.label(t(l, "code"));
                                ui.checkbox(&mut fmt.code, "");
                                ui.label(t(l, "highlight"));
                                ui.checkbox(&mut fmt.highlight, "");
                                ui.label(t(l, "link"));
                                ui.label("");
                            });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui
                                .button(icons::with_label(icons::APPLY, t(l, "apply")))
                                .clicked()
                            {
                                self.begin_change(false);
                                if let Some(ns) = self.doc.styles_library.get_mut(idx_clone) {
                                    ns.name = name;
                                    ns.fmt = fmt;
                                }
                                self.edit_style_dialog = None;
                            }
                            if ui
                                .button(icons::with_label(icons::CANCEL, t(l, "cancel")))
                                .clicked()
                            {
                                self.edit_style_dialog = None;
                            }
                        });
                    });
                if !open {
                    self.edit_style_dialog = Some(idx_clone);
                }
            }
        }
        // Guardado de estilo reutilizable (diálogo de nombre)
        if self.save_style_dialog.is_some() {
            let mut open = true;
            let mut name = self.save_style_dialog.clone().unwrap_or_default();
            egui::Window::new(t(l, "save_style"))
                .frame(modal_frame(self.theme))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label(t(l, "style_name"));
                    ui.add(TextEdit::singleline(&mut name).desired_width(200.0));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui
                            .button(icons::with_label(icons::SAVE, t(l, "save")))
                            .clicked()
                        {
                            if !name.trim().is_empty() {
                                let cur = self.current_fmt();
                                let n = name.trim().to_string();
                                self.begin_change(false);
                                self.doc
                                    .styles_library
                                    .push(NamedStyle { name: n, fmt: cur });
                            }
                            self.save_style_dialog = None;
                        }
                        if ui
                            .button(icons::with_label(icons::CANCEL, t(l, "cancel")))
                            .clicked()
                        {
                            self.save_style_dialog = None;
                        }
                    });
                });
            if !open {
                self.save_style_dialog = None;
            } else if self.save_style_dialog.is_some() {
                self.save_style_dialog = Some(name);
            }
        }
        // Preferencias: atajos de teclado y apariencia (Fase 7)
        if self.show_shortcuts {
            let mut open = true;
            let mut appearance_changed = false;
            let palette = ThemePalette::for_mode(self.theme);
            egui::Window::new(t(l, "shortcuts_title"))
                .frame(modal_frame(self.theme))
                .open(&mut open)
                .resizable(true)
                .default_width(440.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        if ui
                            .selectable_label(
                                self.settings_tab == SettingsTab::Shortcuts,
                                icons::with_label(icons::SHORTCUTS, t(l, "shortcuts_title")),
                            )
                            .clicked()
                        {
                            self.settings_tab = SettingsTab::Shortcuts;
                        }
                        if ui
                            .selectable_label(
                                self.settings_tab == SettingsTab::Appearance,
                                icons::with_label(icons::APPEARANCE, "Apariencia"),
                            )
                            .clicked()
                        {
                            self.settings_tab = SettingsTab::Appearance;
                        }
                    });
                    ui.separator();
                    match self.settings_tab {
                        SettingsTab::Shortcuts => {
                            egui::ScrollArea::vertical()
                                .max_height(420.0)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    egui::Grid::new("shortcuts_grid")
                                        .num_columns(3)
                                        .spacing([10.0, 4.0])
                                        .show(ui, |ui| {
                                            for (name, dm, dk, label_key) in
                                                super::chrome::shortcut_defs()
                                            {
                                                let (m, k) = self
                                                    .shortcut_overrides
                                                    .get(name)
                                                    .copied()
                                                    .unwrap_or((dm, dk));
                                                let capturing =
                                                    self.shortcut_capture == Some(name);
                                                if capturing {
                                                    ui.label(
                                                        RichText::new(t(l, "shortcut_press"))
                                                            .strong(),
                                                    );
                                                } else {
                                                    ui.label(t(l, label_key));
                                                }
                                                let sc = egui::KeyboardShortcut::new(m, k);
                                                let label = if self
                                                    .shortcut_overrides
                                                    .contains_key(name)
                                                {
                                                    RichText::new(ctx.format_shortcut(&sc))
                                                        .strong()
                                                } else {
                                                    RichText::new(ctx.format_shortcut(&sc)).weak()
                                                };
                                                ui.label(label);
                                                if ui
                                                    .button(icons::with_label(
                                                        icons::SHORTCUT_CHANGE,
                                                        t(l, "shortcut_change"),
                                                    ))
                                                    .clicked()
                                                {
                                                    self.shortcut_capture = Some(name);
                                                }
                                                ui.end_row();
                                            }
                                        });
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        if ui
                                            .button(icons::with_label(
                                                icons::SHORTCUT_RESET,
                                                t(l, "shortcuts_reset"),
                                            ))
                                            .clicked()
                                        {
                                            self.shortcut_overrides.clear();
                                            self.shortcut_capture = None;
                                        }
                                    });
                                });
                        }
                        SettingsTab::Appearance => {
                            appearance_changed = appearance_ui(
                                ui,
                                &mut self.theme,
                                &mut self.density,
                                &mut self.layout,
                                l,
                            );
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(format!(
                                    "{}: {} / {} / {}",
                                    t(l, "theme"),
                                    match self.theme {
                                        UiTheme::Dark => icons::with_label(
                                            icons::THEME_DARK,
                                            t(l, "theme_dark"),
                                        ),
                                        UiTheme::Light => icons::with_label(
                                            icons::THEME_LIGHT,
                                            t(l, "theme_light"),
                                        ),
                                    },
                                    match self.density {
                                        UiDensity::Compact => icons::with_label(
                                            super::chrome::density_icon(UiDensity::Compact),
                                            t(l, "density_compact"),
                                        ),
                                        UiDensity::Balanced => icons::with_label(
                                            super::chrome::density_icon(UiDensity::Balanced),
                                            t(l, "density_normal"),
                                        ),
                                        UiDensity::Comfortable => icons::with_label(
                                            super::chrome::density_icon(UiDensity::Comfortable),
                                            t(l, "density_relaxed"),
                                        ),
                                    },
                                    match self.layout {
                                        LayoutPreset::Minimal => icons::with_label(
                                            super::chrome::layout_icon(LayoutPreset::Minimal),
                                            "Minimal",
                                        ),
                                        LayoutPreset::Balanced => icons::with_label(
                                            super::chrome::layout_icon(LayoutPreset::Balanced),
                                            "Balanced",
                                        ),
                                        LayoutPreset::ClassicRibbon => icons::with_label(
                                            super::chrome::layout_icon(
                                                LayoutPreset::ClassicRibbon,
                                            ),
                                            "Classic",
                                        ),
                                    }
                                ))
                                .color(palette.text_muted)
                                .weak(),
                            );
                        }
                    }
                });
            if appearance_changed {
                crate::ui::theme::apply_theme(ctx, self.theme, self.density);
            }
            if !open {
                self.show_shortcuts = false;
                self.shortcut_capture = None;
            }
        }
        self.update_dialog(ctx);
    }

    /// Diálogo de actualizaciones (comprobación manual/automática).
    pub(super) fn update_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_update_dialog {
            return;
        }
        let l = self.lang;
        let mut open = true;
        let mut close = false;
        let mut check_again = false;
        let mut open_url: Option<String> = None;
        egui::Window::new(t(l, "update_title"))
            .frame(modal_frame(self.theme))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.set_min_width(380.0);
                match &self.update_state {
                    UpdateUi::Idle => {
                        ui.label(t(l, "update_check"));
                    }
                    UpdateUi::Checking => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(t(l, "update_checking"));
                        });
                    }
                    UpdateUi::UpToDate(latest) => {
                        ui.label(
                            RichText::new(format!(
                                "{} (v{})",
                                t(l, "update_up_to_date"),
                                latest
                            ))
                            .strong(),
                        );
                    }
                    UpdateUi::Available { current, release } => {
                        ui.label(
                            RichText::new(format!(
                                "{}: v{}",
                                t(l, "update_available_title"),
                                release.version
                            ))
                            .strong(),
                        );
                        ui.label(format!(
                            "{}: v{} · {}: v{}",
                            t(l, "update_current"),
                            current,
                            t(l, "update_latest"),
                            release.version
                        ));
                        if !release.notes.is_empty() {
                            ui.add_space(6.0);
                            egui::ScrollArea::vertical()
                                .max_height(180.0)
                                .show(ui, |ui| {
                                    ui.label(&release.notes);
                                });
                        }
                        ui.add_space(6.0);
                        if ui
                            .button(icons::with_label(
                                icons::UPDATE_OPEN,
                                t(l, "update_open_release"),
                            ))
                            .clicked()
                        {
                            open_url = Some(release.url.clone());
                        }
                    }
                    UpdateUi::Failed(e) => {
                        ui.label(format!("{}: {e}", t(l, "update_failed")));
                    }
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let checking = matches!(self.update_state, UpdateUi::Checking);
                    if ui
                        .add_enabled(
                            !checking,
                            egui::Button::new(icons::with_label(
                                icons::UPDATE_AGAIN,
                                t(l, "update_check_again"),
                            )),
                        )
                        .clicked()
                    {
                        check_again = true;
                    }
                    if ui
                        .button(icons::with_label(icons::UPDATE_CLOSE, t(l, "update_close")))
                        .clicked()
                    {
                        close = true;
                    }
                });
            });
        if let Some(url) = open_url {
            if let Err(e) = crate::update::open_url(&url) {
                self.status = format!("{}: {e}", t(l, "error"));
            }
        }
        if check_again {
            self.start_update_check(ctx);
        }
        if close || !open {
            self.show_update_dialog = false;
        }
    }
}

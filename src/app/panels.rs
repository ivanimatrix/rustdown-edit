//! Paneles laterales (Fase 7): propiedades del documento/bloque (derecha) y
//! miniaturas de página (derecha, solo en vista de página). Ambos editan mediante
//! los mismos helpers con Undo/Redo que la cinta de opciones.

use super::edit::BlockAct;
use super::*;
use crate::highlight;
use crate::i18n::t;
use crate::icons;
use crate::model::*;
use egui::{Align, Color32, Layout, RichText, Ui};

impl App {
    /// Panel de propiedades (lado derecho): documento + bloque activo.
    pub(super) fn properties_panel(&mut self, ctx: &egui::Context) {
        if !self.show_props {
            return;
        }
        let l = self.lang;
        let mut collapse = false;
        egui::SidePanel::right("props_panel")
            .resizable(true)
            .default_width(256.0)
            .min_width(190.0)
            .max_width(380.0)
            .frame(
                egui::Frame::side_top_panel(&ctx.style())
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .stroke(egui::Stroke::NONE),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.strong(RichText::new(t(l, "properties")).size(14.0));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .small_button(icons::COLLAPSE_RIGHT)
                            .on_hover_text(t(l, "properties"))
                            .clicked()
                        {
                            collapse = true;
                        }
                    });
                });
                ui.add_space(4.0);
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(2.0);
                        ui.strong(t(l, "doc_section"));
                        ui.separator();
                        self.doc_props_ui(ui);
                        ui.add_space(8.0);
                        ui.strong(t(l, "block_section"));
                        ui.separator();
                        self.block_props_ui(ui);
                        ui.add_space(6.0);
                    });
            });
        if collapse {
            self.show_props = false;
        }
    }

    /// Propiedades del documento (ajustes de página y numbering) con Undo.
    fn doc_props_ui(&mut self, ui: &mut Ui) {
        let l = self.lang;
        let mut st = self.doc.settings.clone();
        let mut ch = false;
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
        ui.horizontal(|ui| {
            ui.label(t(l, "paper")).on_hover_text(t(l, "paper"));
            egui::ComboBox::from_id_salt("props_paper")
                .selected_text(st.page.name())
                .show_ui(ui, |ui| {
                    for p in PageSize::ALL {
                        ui.selectable_value(&mut st.page, p, p.name());
                    }
                });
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
        ui.horizontal(|ui| {
            ui.label(t(l, "margins"));
            if ui
                .add(egui::Slider::new(&mut st.margin_mm, 0.0..=60.0).suffix(" mm"))
                .changed()
            {
                ch = true;
            }
        });
        ui.horizontal(|ui| {
            ui.label(t(l, "doc_size"));
            let r = ui.add(
                egui::DragValue::new(&mut st.size)
                    .range(6.0..=48.0)
                    .speed(0.1),
            );
            #[cfg(test)]
            {
                self.dbg_size_rect = Some(r.rect);
            }
            if r.changed() {
                ch = true;
            }
        });
        ui.horizontal(|ui| {
            ui.label(t(l, "doc_font"));
            egui::ComboBox::from_id_salt("props_font")
                .selected_text(if st.font.is_empty() {
                    t(l, "default").to_string()
                } else {
                    st.font.clone()
                })
                .width(110.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut st.font, String::new(), t(l, "default"));
                    for f in self.fm.sys.families.clone() {
                        ui.selectable_value(&mut st.font, f.clone(), f);
                    }
                });
        });
        ui.horizontal(|ui| {
            ui.label(t(l, "doc_lang"));
            if ui
                .add(
                    egui::TextEdit::singleline(&mut st.lang)
                        .desired_width(60.0)
                        .hint_text("es"),
                )
                .changed()
            {
                ch = true;
            }
        });
        if ui.checkbox(&mut st.numbering, t(l, "numbering")).changed() {
            ch = true;
        }
        let mut edit_header = false;
        let mut edit_footer = false;
        let mut remove_header = false;
        let mut remove_footer = false;
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(icons::with_label(icons::EDIT, t(l, "edit_header")))
                .clicked()
            {
                edit_header = true;
            }
            if self.doc.has_rich_header() || !self.doc.settings.header.trim().is_empty() {
                if ui
                    .small_button(icons::CLOSE)
                    .on_hover_text(t(l, "remove_header"))
                    .clicked()
                {
                    remove_header = true;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(icons::with_label(icons::EDIT, t(l, "edit_footer")))
                .clicked()
            {
                edit_footer = true;
            }
            if self.doc.has_rich_footer() || !self.doc.settings.footer.trim().is_empty() {
                if ui
                    .small_button(icons::CLOSE)
                    .on_hover_text(t(l, "remove_footer"))
                    .clicked()
                {
                    remove_footer = true;
                }
            }
        });
        ui.label(RichText::new(t(l, "header_hint")).weak().small());
        ui.horizontal(|ui| {
            ui.label(t(l, "skip_pages"));
            if ui
                .add(egui::DragValue::new(&mut st.skip_pages).range(0..=999).speed(1))
                .on_hover_text(t(l, "hf_hint"))
                .changed()
            {
                ch = true;
            }
        });
        if ch
            && (st.page != self.doc.settings.page
                || st.landscape != self.doc.settings.landscape
                || st.margin_mm != self.doc.settings.margin_mm
                || st.mode != self.doc.settings.mode
                || st.font != self.doc.settings.font
                || st.size != self.doc.settings.size
                || st.lang != self.doc.settings.lang
                || st.numbering != self.doc.settings.numbering
                || st.skip_pages != self.doc.settings.skip_pages)
        {
            self.begin_change(false);
            self.doc.settings = st;
        }
        if edit_header {
            self.edit_header();
        }
        if edit_footer {
            self.edit_footer();
        }
        if remove_header {
            self.remove_zone(Zone::Header);
        }
        if remove_footer {
            self.remove_zone(Zone::Footer);
        }
    }

    /// Propiedades del bloque activo (o de la selección multi-bloque).
    fn block_props_ui(&mut self, ui: &mut Ui) {
        let l = self.lang;
        let Some(i) = self.active_idx() else {
            ui.label(RichText::new(t(l, "no_block")).weak());
            return;
        };
        let b = &self.doc.blocks[i];
        let kind = b.kind;
        let uid = b.uid;
        let align = b.align;
        let line = b.line_spacing;
        let space = b.space_after;
        let indent = b.indent;
        let is_code = kind == Kind::Code;
        let code_lang = b.lang.clone();
        let is_image = kind == Kind::Image;
        let is_table = kind == Kind::Table;
        let image_scale = if is_image {
            b.image.as_ref().map(|im| im.scale).unwrap_or(100)
        } else {
            100
        };
        // `b` ya no se usa: el resto del método necesita &mut self.

        egui::Grid::new("props_block")
            .num_columns(2)
            .spacing([8.0, 4.0])
            .show(ui, |ui| {
                ui.label(t(l, "paragraph"));
                let kinds = super::ribbon::kind_options(l);
                let kind_label = kinds
                    .iter()
                    .find(|(k, _)| *k == kind)
                    .map(|(_, s)| s.clone())
                    .unwrap_or_else(|| t(l, "paragraph").to_string());
                egui::ComboBox::from_id_salt("props_kind")
                    .selected_text(kind_label)
                    .show_ui(ui, |ui| {
                        for (k, label) in &kinds {
                            if ui.selectable_label(*k == kind, label).clicked() {
                                self.set_kind(*k);
                            }
                        }
                    });
                ui.end_row();
                ui.label(icons::ALIGN);
                ui.horizontal(|ui| {
                    for (a, icon, key) in [
                        (crate::model::Align::Left, icons::ALIGN_LEFT, "align_left"),
                        (
                            crate::model::Align::Center,
                            icons::ALIGN_CENTER,
                            "align_center",
                        ),
                        (
                            crate::model::Align::Right,
                            icons::ALIGN_RIGHT,
                            "align_right",
                        ),
                    ] {
                        if ui
                            .selectable_label(align == a, icon)
                            .on_hover_text(t(l, key))
                            .clicked()
                        {
                            self.align_selection(a);
                        }
                    }
                });
                ui.end_row();
                ui.label(icons::LINE_SPACING);
                egui::ComboBox::from_id_salt("props_line")
                    .selected_text(format!("{:.2}", line as f32 / 100.0))
                    .show_ui(ui, |ui| {
                        for (v, label) in [
                            (0u8, "1.0"),
                            (115, "1.15"),
                            (130, "1.3"),
                            (150, "1.5"),
                            (200, "2.0"),
                        ] {
                            if ui.selectable_label(line == v, label).clicked() {
                                self.set_line_spacing_selection(v);
                            }
                        }
                    });
                ui.end_row();
                ui.label(t(l, "space_after"));
                let mut sp = space as u32;
                if ui
                    .add(
                        egui::DragValue::new(&mut sp)
                            .range(0..=48)
                            .speed(1.0)
                            .suffix("pt"),
                    )
                    .changed()
                {
                    self.set_space_after_selection(sp as u8);
                }
                ui.end_row();
                ui.label(t(l, "indent"));
                ui.horizontal(|ui| {
                    if ui
                        .button(icons::OUTDENT)
                        .on_hover_text(t(l, "outdent"))
                        .clicked()
                    {
                        self.indent_selection(-1);
                    }
                    if ui
                        .button(icons::INDENT)
                        .on_hover_text(t(l, "indent"))
                        .clicked()
                    {
                        self.indent_selection(1);
                    }
                    ui.label(format!("{}", indent));
                });
                ui.end_row();
                if is_code {
                    ui.label(t(l, "code"));
                    let cur_label = if code_lang.is_empty() {
                        t(l, "plain_text").to_string()
                    } else {
                        highlight::find(&code_lang)
                            .map(|s| s.name.to_string())
                            .unwrap_or_else(|| code_lang.clone())
                    };
                    egui::ComboBox::from_id_salt("props_lang")
                        .selected_text(cur_label)
                        .width(120.0)
                        .show_ui(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .max_height(260.0)
                                .show(ui, |ui| {
                                    if ui
                                        .selectable_label(
                                            code_lang.is_empty(),
                                            icons::with_label(icons::CODE, t(l, "plain_text")),
                                        )
                                        .clicked()
                                    {
                                        self.set_code_lang(String::new());
                                    }
                                    for name in highlight::language_names().iter() {
                                        if ui
                                            .selectable_label(
                                                highlight::find(&code_lang).map(|s| s.name)
                                                    == Some(*name),
                                                icons::with_label(icons::CODE, name),
                                            )
                                            .clicked()
                                        {
                                            self.set_code_lang(name.to_string());
                                        }
                                    }
                                });
                        });
                    ui.end_row();
                }
            });
        if is_image {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(t(l, "image_scale"));
                let mut sc = image_scale as i32;
                if ui
                    .add(egui::DragValue::new(&mut sc).range(5..=400).suffix("%"))
                    .changed()
                {
                    self.apply_block_actions(vec![BlockAct::ImageScale(i, sc.clamp(5, 400) as u8)]);
                }
            });
            if ui
                .button(icons::with_label(icons::IMAGE_EDIT, t(l, "edit_image")))
                .clicked()
            {
                self.image_edit_dialog = Some(i);
            }
        }
        if is_table {
            ui.add_space(4.0);
            if ui
                .button(icons::with_label(
                    icons::TABLE_CAPTION,
                    t(l, "table_caption"),
                ))
                .clicked()
            {
                self.table_caption_dialog = Some(uid);
            }
        }
    }

    /// Cambia el lenguaje de resaltado del bloque de código activo (con Undo).
    fn set_code_lang(&mut self, name: String) {
        if let Some(i) = self.active_idx() {
            if self.doc.blocks[i].kind == Kind::Code {
                self.begin_change(true);
                self.doc.blocks[i].lang = name.clone();
                self.last_code_lang = name;
            }
        }
    }

    // ───────────── miniaturas ─────────────

    /// Panel de miniaturas de página (solo en vista de página, Fase 7).
    pub(super) fn thumbnails_panel(&mut self, ctx: &egui::Context) {
        if !self.show_thumbs || self.doc.settings.mode != ViewMode::Page {
            return;
        }
        let l = self.lang;
        let st = self.doc.settings.clone();
        let (pw, ph) = st.page_mm();
        let pxmm = 96.0 / 25.4 * self.zoom;
        let page_content = (ph - 2.0 * st.margin_mm).max(10.0) * pxmm;
        let margin = st.margin_mm * pxmm;
        let sheet = self.sheet_rect;
        let n_pages = self.page_count();
        // Bloques en coordenadas relativas a su página (invariantes al desplazamiento).
        let items: Vec<(usize, u64, egui::Rect)> = self
            .block_rects
            .iter()
            .filter(|(_, r)| sheet != egui::Rect::NOTHING && r.width() > 0.0)
            .map(|(uid, r)| {
                let rel = r.left_top() - sheet.left_top();
                let rel_y = (rel.y - margin).max(0.0);
                let k = ((rel_y / page_content).floor() as i32).max(0) as usize;
                (
                    k,
                    *uid,
                    egui::Rect::from_min_size(
                        egui::pos2(rel.x.max(0.0), rel_y - k as f32 * page_content),
                        egui::vec2(r.width(), r.height()),
                    ),
                )
            })
            .collect();
        // Página que contiene el bloque activo (para resaltarla).
        let active_page = self
            .active
            .and_then(|u| items.iter().find(|(_, iu, _)| *iu == u))
            .map(|(k, _, _)| *k);
        egui::SidePanel::right("thumbs_panel")
            .resizable(true)
            .default_width(176.0)
            .min_width(120.0)
            .max_width(300.0)
            .frame(
                egui::Frame::side_top_panel(&ctx.style())
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .stroke(egui::Stroke::NONE),
            )
            .show(ctx, |ui| {
                ui.add_space(2.0);
                ui.strong(RichText::new(t(l, "thumbnails")).size(14.0));
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let tw = (ui.available_width() - 10.0).max(60.0);
                        let s = tw / (pw * pxmm).max(1.0);
                        let th = (ph * pxmm) * s;
                        for k in 0..n_pages {
                            let (rect, resp) =
                                ui.allocate_exact_size(egui::vec2(tw, th), egui::Sense::click());
                            let painter = ui.painter();
                            // Hoja en blanco con borde.
                            painter.rect_filled(
                                rect,
                                2.0,
                                if Some(k) == active_page {
                                    Color32::from_rgb(225, 236, 255)
                                } else {
                                    Color32::WHITE
                                },
                            );
                            painter.rect_stroke(
                                rect,
                                2.0,
                                egui::Stroke::new(
                                    if Some(k) == active_page { 2.0 } else { 1.0 },
                                    if Some(k) == active_page {
                                        Color32::from_rgb(60, 120, 230)
                                    } else {
                                        Color32::from_gray(160)
                                    },
                                ),
                                egui::StrokeKind::Inside,
                            );
                            // Bloques de esta página.
                            for (_, _, br) in items.iter().filter(|(bk, _, _)| *bk == k) {
                                let mini = egui::Rect::from_min_size(
                                    rect.min + br.min.to_vec2() * s,
                                    egui::vec2(br.width() * s, (br.height() * s).max(2.0)),
                                )
                                .intersect(rect);
                                if mini.height() > 1.0 {
                                    painter.rect_filled(
                                        mini,
                                        1.0,
                                        Color32::from_rgb(150, 175, 220),
                                    );
                                }
                            }
                            painter.text(
                                rect.left_bottom() + egui::vec2(0.0, 12.0),
                                egui::Align2::LEFT_TOP,
                                format!("{}", k + 1),
                                egui::FontId::proportional(11.0),
                                Color32::from_gray(120),
                            );
                            if resp.clicked() {
                                self.jump_to_thumb_page(k, &items);
                            }
                            resp.on_hover_text(format!("{} {}", t(l, "pages"), k + 1));
                        }
                        ui.add_space(8.0);
                    });
            });
    }

    /// Salta a la página `k` de las miniaturas: desplaza la vista al primer bloque de esa página.
    fn jump_to_thumb_page(&mut self, k: usize, items: &[(usize, u64, egui::Rect)]) {
        let target = items
            .iter()
            .filter(|(bk, _, _)| *bk >= k)
            .min_by(|a, b| a.0.cmp(&b.0).then_with(|| a.2.top().total_cmp(&b.2.top())))
            .or_else(|| items.iter().max_by(|a, b| a.2.top().total_cmp(&b.2.top())));
        if let Some((_, uid, _)) = target {
            self.scroll_to_uid = Some(*uid);
        }
    }

    /// Número de páginas aprox. en modo página (misma matemática que la barra de estado).
    pub(crate) fn page_count(&self) -> usize {
        if self.doc.settings.mode != ViewMode::Page {
            return 0;
        }
        let (_, ph) = self.doc.settings.page_mm();
        let page_px = (ph - 2.0 * self.doc.settings.margin_mm).max(10.0) * 96.0 / 25.4 * self.zoom;
        ((self.content_h / page_px).ceil() as usize).max(1)
    }
}

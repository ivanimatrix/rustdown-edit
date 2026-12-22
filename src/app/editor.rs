//! Renderizado del editor WYSIWYG: layout de texto, bloques, tablas e imágenes.

use super::edit::{table_menu, BlockAct, TableOp};
use super::*;
use crate::highlight;
use crate::i18n::t;
use crate::icons;
use crate::images;
use crate::model::*;
use egui::text::{CCursor, CCursorRange, LayoutJob, TextFormat};
use egui::{Align, Color32, FontId, Id, Key, Layout, RichText, Sense, Stroke, TextEdit, Ui};
use std::sync::Arc;

pub(super) struct JobCtx<'a> {
    pub(super) kind: Kind,
    pub(super) base_pt: f32,
    pub(super) pxpt: f32,
    pub(super) base_font: &'a str,
    pub(super) mono: &'a str,
    pub(super) names: &'a [String],
    /// Lenguaje del bloque de código (para el resaltado de sintaxis).
    pub(super) lang: &'a str,
    /// Interlineado del bloque en porcentaje (0 = el del documento).
    pub(super) line_spacing: u8,
}

fn text_format(f: Fmt, c: &JobCtx, fm: &mut FontMgr) -> TextFormat {
    let heading = matches!(c.kind, Kind::Heading(_));
    let in_code = c.kind == Kind::Code;
    let mono = in_code || f.code || f.math;
    let bold = (f.bold || heading) && !in_code;
    let italic = f.italic && !in_code;
    let fam = if mono {
        c.mono
    } else if f.font != 0
        && !c
            .names
            .get(f.font as usize)
            .map(|s| s.is_empty())
            .unwrap_or(true)
    {
        c.names[f.font as usize].as_str()
    } else {
        c.base_font
    };
    let (family, stat) = fm.family(fam, bold, italic, mono);
    let mut pt = if f.size != 0 && !in_code {
        f.size as f32
    } else {
        c.base_pt
    };
    let mut valign = Align::BOTTOM;
    if (f.sup || f.sub) && !in_code {
        pt *= 0.72;
        if f.sup {
            valign = Align::TOP;
        }
    }
    let color = match f.color {
        Some(col) if !in_code => c32(col),
        _ if f.link != 0 => Color32::from_rgb(5, 99, 193),
        _ if f.math && !in_code => Color32::from_rgb(90, 60, 140),
        _ if c.kind == Kind::Quote => Color32::from_gray(85),
        _ => Color32::BLACK,
    };
    let line = |on: bool| {
        if on {
            Stroke::new(1.0_f32, color)
        } else {
            Stroke::NONE
        }
    };
    let line_height = if c.line_spacing >= 100 {
        Some(c.base_pt * c.pxpt * c.line_spacing.clamp(100, 250) as f32 / 100.0)
    } else {
        None
    };
    TextFormat {
        font_id: FontId::new(pt * c.pxpt, family),
        line_height,
        color,
        italics: italic && !stat.italic,
        underline: line((f.underline || f.link != 0) && !in_code),
        strikethrough: line(f.strike && !in_code),
        background: if f.highlight && !in_code {
            Color32::from_rgb(255, 241, 150)
        } else if f.code && !in_code {
            Color32::from_gray(234)
        } else {
            Color32::TRANSPARENT
        },
        valign,
        ..Default::default()
    }
}

/// Añade `chars[start..end]` al trabajo; si hay coincidencias de búsqueda en ese tramo,
/// las pinta con fondo resaltado (Fase 6).
fn append_marked(
    job: &mut LayoutJob,
    chars: &[char],
    start: usize,
    end: usize,
    base: &TextFormat,
    hl: &[(usize, usize)],
) {
    if start >= end {
        return;
    }
    if hl.is_empty() {
        let s: String = chars[start..end].iter().collect();
        job.append(&s, 0.0, base.clone());
        return;
    }
    let mut pos = start;
    for &(lo, hi) in hl {
        if hi <= pos {
            continue;
        }
        if lo >= end {
            break;
        }
        let a = lo.max(pos);
        let b = hi.min(end);
        if a >= b {
            continue;
        }
        if a > pos {
            let s: String = chars[pos..a].iter().collect();
            job.append(&s, 0.0, base.clone());
        }
        let mut mf = base.clone();
        mf.background = Color32::from_rgb(255, 214, 102);
        let s: String = chars[a..b].iter().collect();
        job.append(&s, 0.0, mf);
        pos = b;
    }
    if pos < end {
        let s: String = chars[pos..end].iter().collect();
        job.append(&s, 0.0, base.clone());
    }
}

pub(super) fn build_job(
    text: &str,
    styles: &[Fmt],
    c: &JobCtx,
    fm: &mut FontMgr,
    wrap: f32,
) -> LayoutJob {
    build_job_marked(text, styles, c, fm, wrap, &[])
}

/// Como `build_job`, resaltando las coincidencias de búsqueda en caracteres.
pub(super) fn build_job_marked(
    text: &str,
    styles: &[Fmt],
    c: &JobCtx,
    fm: &mut FontMgr,
    wrap: f32,
    hl: &[(usize, usize)],
) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap;
    let chars: Vec<char> = text.chars().collect();
    if c.kind == Kind::Code && highlight::find(c.lang).is_some() {
        let base = text_format(Fmt::default(), c, fm);
        let mut pos = 0usize;
        for (frag, tok) in highlight::tokens(c.lang, text) {
            let mut tf = base.clone();
            if let Some(col) = highlight::tok_color(tok) {
                tf.color = c32(col);
            }
            let n = frag.chars().count();
            append_marked(&mut job, &chars, pos, pos + n, &tf, hl);
            pos += n;
        }
        if job.sections.is_empty() {
            job.append("", 0.0, base);
        }
        return job;
    }
    let get = |k: usize| {
        styles
            .get(k)
            .copied()
            .unwrap_or_else(|| styles.last().copied().unwrap_or_default())
    };
    let mut start = 0;
    while start < chars.len() {
        let f = get(start);
        let mut end = start + 1;
        while end < chars.len() && get(end) == f {
            end += 1;
        }
        let tf = text_format(f, c, fm);
        append_marked(&mut job, &chars, start, end, &tf, hl);
        start = end;
    }
    if chars.is_empty() {
        job.append("", 0.0, text_format(Fmt::default(), c, fm));
    }
    job
}

/// Colores de la banda visual de una zona editable: (fondo, borde, acento).
fn zone_colors(zone: Zone) -> (Color32, Color32, Color32) {
    match zone {
        Zone::Header => (
            Color32::from_rgb(239, 246, 255),
            Color32::from_rgb(172, 198, 232),
            Color32::from_rgb(33, 86, 160),
        ),
        Zone::Footer => (
            Color32::from_rgb(253, 247, 236),
            Color32::from_rgb(226, 205, 172),
            Color32::from_rgb(138, 92, 28),
        ),
        Zone::Body => (Color32::TRANSPARENT, Color32::TRANSPARENT, Color32::BLACK),
    }
}

#[derive(Clone, Copy)]
struct ZoneBand {
    zone: Zone,
    top: f32,
    fill_idx: egui::layers::ShapeIdx,
    stroke_idx: egui::layers::ShapeIdx,
}

fn zone_band_rect(
    top: f32,
    bottom: f32,
    content_left: f32,
    content_w: f32,
) -> egui::Rect {
    // La banda ocupa exactamente la caja de texto principal: sus márgenes
    // izquierdo y derecho coinciden con los del cuerpo.
    egui::Rect::from_min_max(
        egui::pos2(content_left, top),
        egui::pos2(content_left + content_w, bottom.max(top + 1.0)),
    )
}

fn close_zone_band(
    ui: &mut Ui,
    band: ZoneBand,
    content_left: f32,
    content_w: f32,
    z: f32,
) -> egui::Rect {
    ui.add_space(4.0 * z);
    let rect = zone_band_rect(band.top, ui.cursor().top(), content_left, content_w);
    let (fill, border, _) = zone_colors(band.zone);
    let painter = ui.painter();
    painter.set(band.fill_idx, egui::Shape::rect_filled(rect, 6.0, fill));
    painter.set(
        band.stroke_idx,
        egui::Shape::rect_stroke(
            rect,
            6.0,
            Stroke::new(1.0_f32, border),
            egui::StrokeKind::Inside,
        ),
    );
    rect
}

impl App {
    pub(super) fn source_ui(&mut self, ui: &mut Ui) {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let r = ui.add_sized(
                    ui.available_size(),
                    TextEdit::multiline(&mut self.source)
                        .code_editor()
                        .desired_width(f32::INFINITY)
                        .lock_focus(true),
                );
                if r.changed() {
                    self.dirty = true;
                }
            });
    }

    pub(super) fn editor_ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.multi_selection_input(&ctx);
        let l = self.lang;
        let z = self.zoom;
        let pad = match self.density {
            UiDensity::Compact => 8.0,
            UiDensity::Balanced => 14.0,
            UiDensity::Comfortable => 20.0,
        };
        let pxmm = 96.0 / 25.4 * z;
        let pxpt = 96.0 / 72.0 * z;
        let st = self.doc.settings.clone();
        let (pw, ph) = st.page_mm();
        let page_mode = st.mode == ViewMode::Page;
        let avail = ui.available_width();
        let sheet_w = if page_mode {
            pw * pxmm
        } else {
            (avail - pad * 2.0).clamp(240.0, 900.0 * z)
        };
        let margin = if page_mode {
            st.margin_mm * pxmm
        } else {
            pad * 2.0 * z
        };
        let content_w = (sheet_w - 2.0 * margin).max(80.0);
        let min_h = if page_mode { ph * pxmm } else { 0.0 };
        let nums = self.doc.numbering();
        // Numeración automática de leyendas de figuras y tablas (Fase 6).
        let numbering_on = st.numbering;
        let caps = if numbering_on {
            self.doc.caption_numbers()
        } else {
            vec![]
        };
        let (fig_lbl, tab_lbl) = crate::model::numbering_labels(&st.lang);
        let base_font = if st.font.is_empty() {
            self.fm.sys.sans.clone()
        } else {
            st.font.clone()
        };
        let mono = self.fm.sys.mono.clone();
        let names = self.doc.fonts.clone();
        let sizes: Vec<f32> = self
            .doc
            .blocks
            .iter()
            .map(|b| self.doc.base_size(b))
            .collect();
        let (hl_query, hl_case, hl_on) = (
            self.find_query.clone(),
            self.find_case,
            self.show_find && !self.find_query.is_empty(),
        );
        let mut acts: Vec<BlockAct> = vec![];
        let lang_names = highlight::language_names();
        let mut new_active: Option<u64> = None;
        let mut new_sel: Option<(usize, usize)> = None;
        let mut toggle_task: Option<usize> = None;
        let mut any_text_change = false;
        let mut open_url: Option<String> = None;
        let mut jump_link: Option<u64> = None;
        let mut remove_zone: Option<Zone> = None;
        let hf_preview = if page_mode && self.doc.has_header_footer() {
            Some((
                crate::export::title_of(&self.doc),
                crate::header_footer::today_iso(),
            ))
        } else {
            None
        };

        // Si el usuario escribe sin tener ningún campo enfocado, el texto va al último bloque activo.
        // Excepción: si este frame hubo un clic o soltada de botón (p. ej. sobre el campo de
        // tamaño de la cinta), el foco llegará a ese campo en el frame siguiente; no hay que
        // robar la escritura para el documento.
        let typing = ctx.input(|i| {
            i.events
                .iter()
                .any(|e| matches!(e, egui::Event::Text(t) if t.chars().any(|c| !c.is_control())))
        });
        let pointer_clicking = ctx.input(|i| i.pointer.any_pressed() || i.pointer.any_released());
        if typing
            && self.focus_req.is_none()
            && self.focus_cell.is_none()
            && ctx.memory(|m| m.focused().is_none())
            && !pointer_clicking
        {
            let target = self
                .active_idx()
                .map(|i| {
                    (
                        self.doc.blocks[i].uid,
                        self.sel,
                        self.doc.blocks[i].styles.len(),
                    )
                })
                .or_else(|| {
                    self.doc
                        .blocks
                        .iter()
                        .find(|b| Self::is_text_block(b))
                        .map(|b| (b.uid, (0, 0), b.styles.len()))
                });
            if let Some((u, (a, b), n)) = target {
                self.focus_req = Some((u, a.min(n), b.min(n)));
            }
        }

        let mut forced = false;
        if let Some((uid, a, b)) = self.focus_req.take() {
            forced = true;
            let id = Id::new(("blk", uid));
            ctx.memory_mut(|m| m.request_focus(id));
            let mut s = TextEdit::load_state(&ctx, id).unwrap_or_default();
            s.cursor.set_char_range(Some(CCursorRange {
                primary: CCursor::new(b),
                secondary: CCursor::new(a),
            }));
            s.store(&ctx, id);
            self.active = Some(uid);
            self.sel = (a, b);
        }

        if let Some(u) = self.focus_cell.take() {
            let id = Id::new(("cell", u));
            ctx.memory_mut(|m| m.request_focus(id));
            if let Some((a, b)) = self.focus_cell_range.take() {
                let mut s = TextEdit::load_state(&ctx, id).unwrap_or_default();
                s.cursor.set_char_range(Some(CCursorRange {
                    primary: CCursor::new(b),
                    secondary: CCursor::new(a),
                }));
                s.store(&ctx, id);
            }
        }

        let mut frame_rect = egui::Rect::NOTHING;
        let mut rects: Vec<(u64, egui::Rect)> = vec![];
        let mut content_end = 0.0f32;
        let mut bg_click: Option<egui::Pos2> = None;
        #[cfg(test)]
        let mut dbg_zone_bands: Vec<(Zone, egui::Rect)> = vec![];
        egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(pad);
            // Fondo de la hoja (creado antes que los bloques, así los bloques tienen prioridad).
            let bg = ui.interact(self.sheet_rect, Id::new("sheet_bg"), Sense::click());
            if bg.clicked() {
                bg_click = bg.interact_pointer_pos();
            }
            let side = ((avail - sheet_w) / 2.0).max(0.0);
            ui.horizontal_top(|ui| {
                ui.add_space(side);
                let fr = egui::Frame::new().fill(Color32::WHITE).shadow(egui::Shadow { offset: [0, 2], blur: 14, spread: 0, color: Color32::from_black_alpha(70) }).show(ui, |ui| {
                    *ui.visuals_mut() = egui::Visuals::light();
                    ui.vertical(|ui| {
                    ui.set_width(sheet_w);
                    ui.set_min_height(min_h);
                    ui.add_space(margin);
                    ui.horizontal_top(|ui| {
                        ui.add_space(margin);
                        ui.vertical(|ui| {
                            ui.set_width(content_w);
                            ui.spacing_mut().item_spacing.y = 0.0;
                            let content_left = ui.cursor().left();
                            let n = self.doc.blocks.len();
                            let mut active_band: Option<ZoneBand> = None;
                            for i in 0..n {
                                let uid = self.doc.blocks[i].uid;
                                let kind = self.doc.blocks[i].kind;
                                let zone = self.doc.blocks[i].zone;
                                let level = self.doc.blocks[i].level;
                                let id = Id::new(("blk", uid));
                                let base_pt = sizes[i];
                                let prev_zone = if i == 0 {
                                    None
                                } else {
                                    Some(self.doc.blocks[i - 1].zone)
                                };
                                // En Word la cabecera y el pie se editan directamente en la hoja:
                                // se dibujan dentro de una banda con fondo y borde propios que las
                                // distingue del cuerpo, con su etiqueta y botón para quitarlas.
                                if prev_zone.is_some() && prev_zone != Some(zone) {
                                    if let Some(band) = active_band.take() {
                                        let rect = close_zone_band(
                                            ui,
                                            band,
                                            content_left,
                                            content_w,
                                            z,
                                        );
                                        #[cfg(test)]
                                        dbg_zone_bands.push((band.zone, rect));
                                        ui.add_space(8.0 * z);
                                    }
                                }
                                if zone != Zone::Body && prev_zone != Some(zone) {
                                    ui.add_space(4.0 * z);
                                    let top = ui.cursor().top();
                                    let fill_idx = ui.painter().add(egui::Shape::Noop);
                                    let stroke_idx = ui.painter().add(egui::Shape::Noop);
                                    active_band = Some(ZoneBand {
                                        zone,
                                        top,
                                        fill_idx,
                                        stroke_idx,
                                    });
                                    let (_, _, accent) = zone_colors(zone);
                                    ui.add_space(4.0 * z);
                                    ui.horizontal(|ui| {
                                        let zone_icon = if zone == Zone::Header {
                                            icons::HEADER
                                        } else {
                                            icons::FOOTER
                                        };
                                        ui.label(
                                            RichText::new(format!(
                                                "{} {}",
                                                zone_icon,
                                                t(l, zone.key())
                                            ))
                                                .size((10.0 * z).max(9.0))
                                                .strong()
                                                .color(accent),
                                        );
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                let tip = t(
                                                    l,
                                                    if zone == Zone::Header {
                                                        "remove_header"
                                                    } else {
                                                        "remove_footer"
                                                    },
                                                );
                                                if ui
                                                    .small_button(icons::CLOSE)
                                                    .on_hover_text(tip)
                                                    .clicked()
                                                {
                                                    remove_zone = Some(zone);
                                                }
                                            },
                                        );
                                    });
                                    ui.separator();
                                    ui.add_space(4.0 * z);
                                }
                                ui.add_space(match kind {
                                    Kind::Heading(h) => (12.0 - h as f32).max(4.0) * z,
                                    _ => 0.0,
                                });
                                if kind == Kind::Rule {
                                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(content_w, 16.0 * z), Sense::click());
                                    ui.painter().hline(rect.x_range(), rect.center().y, Stroke::new(1.0_f32, Color32::from_gray(120)));
                                    resp.context_menu(|ui| {
                                        if ui
                                            .button(icons::with_label(
                                                icons::DELETE,
                                                t(l, "delete_rule"),
                                            ))
                                            .clicked()
                                        {
                                            acts.push(BlockAct::DelRule(i));
                                            ui.close_menu();
                                        }
                                    });
                                    continue;
                                }
                                if kind == Kind::Image {
                                    let (src, scale) = self.doc.blocks[i].image.as_ref().map(|im| (im.src.clone(), im.scale)).unwrap_or((String::new(), 100));
                                    let base = self.path.as_ref().and_then(|p| p.parent()).map(|p| p.to_path_buf());
                                    // Seguridad: solo cargar imágenes de referencias seguras
                                    let path = images::resolve(&src, base.as_deref());
                                    let safe = images::is_safe_image_ref(&src, base.as_deref());
                                    if !self.images.contains_key(&path) {
                                        let loaded = if safe {
                                            images::load_rgba(&path, 2048).map(|(ow, oh, w, h, px)| {
                                                let tex = ctx.load_texture(path.to_string_lossy().to_string(), egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &px), egui::TextureOptions::LINEAR);
                                                (tex, ow, oh)
                                            })
                                        } else {
                                            None
                                        };
                                        self.images.insert(path.clone(), loaded);
                                    }
                                    // Leyenda mostrada: caption del diálogo o el texto (alt) persistido.
                                    let mut alt = self.doc.blocks[i]
                                        .image
                                        .as_ref()
                                        .map(|im| im.caption.clone())
                                        .filter(|c| !c.is_empty())
                                        .unwrap_or_else(|| self.doc.blocks[i].text.clone());
                                    if numbering_on && !alt.trim().is_empty() {
                                        alt = format!(
                                            "{}{}",
                                            crate::model::caption_prefix(fig_lbl, caps[i].0),
                                            alt
                                        );
                                    }
                                    let resp = match self.images.get(&path).and_then(|o| o.as_ref()) {
                                        Some((tex, ow, oh)) => {
                                            let w = images::display_w(*ow as f32, content_w / z, scale) * z;
                                            let h = w * *oh as f32 / (*ow).max(1) as f32;
                                            ui.add(egui::Image::new((tex.id(), egui::vec2(w, h))).sense(Sense::click()))
                                        }
                                        None => ui.add(egui::Label::new(RichText::new(format!("{} {} ({})", icons::IMAGE, src, t(l, "image_missing"))).color(Color32::from_rgb(180, 60, 60))).sense(Sense::click())),
                                    };
                                    if !alt.is_empty() {
                                        ui.label(RichText::new(alt).size(base_pt * pxpt * 0.85).color(Color32::from_gray(100)));
                                    }
                                    resp.context_menu(|ui| {
                                        for pct in [25u8, 50, 75, 100] {
                                            if ui
                                                .button(icons::with_label(
                                                    icons::SCALE,
                                                    &format!("{pct}%"),
                                                ))
                                                .clicked()
                                            {
                                                acts.push(BlockAct::ImageScale(i, pct));
                                                ui.close_menu();
                                            }
                                        }
                                        ui.separator();
                                        if ui
                                            .button(icons::with_label(
                                                icons::IMAGE_EDIT,
                                                t(l, "edit_image"),
                                            ))
                                            .clicked()
                                        {
                                            self.image_edit_dialog = Some(i);
                                            ui.close_menu();
                                        }
                                        if ui
                                            .button(icons::with_label(
                                                icons::DELETE,
                                                t(l, "delete_image"),
                                            ))
                                            .clicked()
                                        {
                                            acts.push(BlockAct::DelRule(i));
                                            ui.close_menu();
                                        }
                                    });
                                    ui.add_space(7.0 * z);
                                    continue;
                                }
                                if kind == Kind::Table {
                                    let buid = uid;
                                    let (nrows, ncols, aligns, tcap) = {
                                        let tb = self.doc.blocks[i].table.get_or_insert_with(|| TableData::new(2, 2));
                                        tb.normalize();
                                        (tb.rows.len(), tb.cols().max(1), tb.aligns.clone(), tb.caption.clone())
                                    };
                                    // Leyenda de la tabla encima (con número si la numeración está activa).
                                    if !tcap.trim().is_empty() {
                                        let mut label = tcap.clone();
                                        if numbering_on {
                                            label = format!(
                                                "{}{}",
                                                crate::model::caption_prefix(tab_lbl, caps[i].1),
                                                label
                                            );
                                        }
                                        ui.label(
                                            RichText::new(label)
                                                .size(base_pt * pxpt * 0.85)
                                                .color(Color32::from_gray(100)),
                                        );
                                        ui.add_space(2.0 * z);
                                    }
                                    let cw = content_w / ncols as f32;
                                    let pad = (4.0 * z).min(30.0) as i8;
                                    for r in 0..nrows {
                                        ui.horizontal_top(|ui| {
                                            ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                                            for c in 0..ncols {
                                                let fill = if r == 0 { Color32::from_gray(238) } else { Color32::WHITE };
                                                egui::Frame::new().fill(fill).stroke(Stroke::new(1.0_f32, Color32::from_gray(170))).inner_margin(egui::Margin::same(pad)).show(ui, |ui| {
                                                    ui.set_width((cw - 2.0 * pad as f32 - 2.0).max(20.0));
                                                    let jc = JobCtx { kind: if r == 0 { Kind::Heading(5) } else { Kind::Para }, base_pt: st.size, pxpt, base_font: &base_font, mono: &mono, names: &names, lang: "", line_spacing: 0 };
                                                    let cell_uid = self.doc.blocks[i].table.as_ref().unwrap().rows[r][c].uid;
                                                    let cid = Id::new(("cell", cell_uid));
                                                    if ctx.memory(|m| m.has_focus(cid)) {
                                                        if take_key(&ctx, Key::Enter, false, false) {
                                                            acts.push(BlockAct::Table(buid, TableOp::EnterDown(r, c)));
                                                        }
                                                        if r + 1 == nrows && c + 1 == ncols && take_key(&ctx, Key::Tab, false, false) {
                                                            acts.push(BlockAct::Table(buid, TableOp::AppendRow));
                                                        }
                                                    }
                                                    let cell = &mut self.doc.blocks[i].table.as_mut().unwrap().rows[r][c];
                                                    let cell_hl = if hl_on {
                                                        Self::find_matches_in(&cell.text, &hl_query, hl_case, self.find_regex)
                                                    } else {
                                                        vec![]
                                                    };
                                                    let Block { text, styles, shadow, .. } = cell;
                                                    let fm = &mut self.fm;
                                                    let mut changed_here = false;
                                                    let cell_hl_ref = &cell_hl;
                                                    let mut layouter = |ui: &Ui, s: &str, wrap: f32| -> Arc<egui::Galley> {
                                                        if s != shadow.as_str() && sync_styles(shadow, s, styles, None) {
                                                            changed_here = true;
                                                        }
                                                        let job = build_job_marked(s, styles, &jc, fm, wrap, cell_hl_ref);
                                                        ui.fonts(|f| f.layout_job(job))
                                                    };
                                                    let cur_al = aligns.get(c).copied().unwrap_or_default();
                                                    let al = match cur_al {
                                                        crate::model::Align::Center => egui::Align::Center,
                                                        crate::model::Align::Right => egui::Align::Max,
                                                        _ => egui::Align::Min,
                                                    };
                                                    let w = ui.available_width();
                                                    let out = TextEdit::multiline(text).id(cid).frame(false).desired_width(w).desired_rows(1).margin(egui::Margin::ZERO).horizontal_align(al).layouter(&mut layouter).show(ui);
                                                    if changed_here {
                                                        any_text_change = true;
                                                    }
                                                    if out.response.has_focus() || out.response.clicked() || out.response.secondary_clicked() {
                                                        self.active_cell = Some((buid, r, c));
                                                    }
                                                    if out.response.has_focus() {
                                                        if let Some(cr) = out.cursor_range {
                                                            self.cell_sel = (cr.secondary.ccursor.index, cr.primary.ccursor.index);
                                                        }
                                                    }
                                                    out.response.context_menu(|ui| {
                                                        let mut ops = vec![];
                                                        table_menu(ui, l, r, c, nrows, ncols, cur_al, &mut ops);
                                                        for op in ops {
                                                            acts.push(BlockAct::Table(buid, op));
                                                        }
                                                        ui.separator();
                                                        if ui
                                                            .button(icons::with_label(
                                                                icons::TABLE_CAPTION,
                                                                t(l, "table_caption"),
                                                            ))
                                                            .clicked()
                                                        {
                                                            self.table_caption_dialog = Some(buid);
                                                            ui.close_menu();
                                                        }
                                                    });
                                                });
                                            }
                                        });
                                    }
                                    ui.add_space(7.0 * z);
                                    continue;
                                }
                                let has_focus = ctx.memory(|m| m.has_focus(id));
                                let pre: Option<(usize, usize)> = if has_focus { TextEdit::load_state(&ctx, id).and_then(|s| s.cursor.char_range()).map(|r| (r.secondary.index, r.primary.index)) } else { None };
                                if has_focus {
                                    let enter = if kind == Kind::Code { take_key(&ctx, Key::Enter, false, true) } else { take_key(&ctx, Key::Enter, false, false) };
                                    if enter {
                                        let (a, b) = pre.unwrap_or((0, 0));
                                        acts.push(if kind == Kind::Code { BlockAct::ExitCode(i) } else { BlockAct::Enter { idx: i, a, b } });
                                    }
                                    if let Some((a, b)) = pre {
                                        if a == 0 && b == 0 && take_key(&ctx, Key::Backspace, false, false) {
                                            acts.push(BlockAct::BackStart(i));
                                        }
                                    }
                                    if kind != Kind::Code {
                                        if take_key(&ctx, Key::Tab, false, false) {
                                            acts.push(BlockAct::Indent(i, 1));
                                        }
                                        if take_key(&ctx, Key::Tab, true, false) {
                                            acts.push(BlockAct::Indent(i, -1));
                                        }
                                    }
                                }
                                let mut pf = match self.pending {
                                    Some((u, f)) if u == uid => Some(f),
                                    _ => None,
                                };
                                let had_pending = pf.is_some();
                                let mut text_changed = false;
                                let mut out: Option<egui::text_edit::TextEditOutput> = None;
                                let blk_lang = self.doc.blocks[i].lang.clone();
                                let task = self.doc.blocks[i].task;
                                let blk_align = self.doc.blocks[i].align;
                                let blk_indent = self.doc.blocks[i].indent;
                                let blk_line = self.doc.blocks[i].line_spacing;
                                let blk_space = self.doc.blocks[i].space_after;
                                let footnote = self.doc.blocks[i].footnote.clone();
                                let footnote_cont =
                                    i > 0 && self.doc.blocks[i - 1].footnote == footnote;
                                let jc = JobCtx { kind, base_pt, pxpt, base_font: &base_font, mono: &mono, names: &names, lang: &blk_lang, line_spacing: blk_line };
                                let blk_hl = if hl_on {
                                    Self::find_matches_in(&self.doc.blocks[i].text, &hl_query, hl_case, self.find_regex)
                                } else {
                                    vec![]
                                };
                                let blk_hl_ref = &blk_hl;
                                let mut edit = |ui: &mut Ui, width: f32| {
                                    let blk = &mut self.doc.blocks[i];
                                    let Block { text, styles, shadow, .. } = blk;
                                    let fm = &mut self.fm;
                                    let mut layouter = |ui: &Ui, s: &str, wrap: f32| -> Arc<egui::Galley> {
                                        if s != shadow.as_str() {
                                            if sync_styles(shadow, s, styles, pf.take()) {
                                                text_changed = true;
                                            }
                                        }
                                        let job = build_job_marked(s, styles, &jc, fm, wrap, blk_hl_ref);
                                        ui.fonts(|f| f.layout_job(job))
                                    };
                                    let halign = match blk_align {
                                        crate::model::Align::Left => Align::Min,
                                        crate::model::Align::Center => Align::Center,
                                        crate::model::Align::Right => Align::Max,
                                    };
                                    out = Some(TextEdit::multiline(text).id(id).frame(false).desired_width(width).desired_rows(1).lock_focus(true).margin(egui::Margin::ZERO).horizontal_align(halign).layouter(&mut layouter).show(ui));
                                };
                                let mut row = |ui: &mut Ui, edit: &mut dyn FnMut(&mut Ui, f32)| {
                                    ui.horizontal_top(|ui| {
                                        ui.spacing_mut().item_spacing.x = 0.0;
                                        if blk_indent > 0 {
                                            ui.add_space(24.0 * z * blk_indent as f32);
                                        }
                                        let mut used = 0.0;
                                        match kind {
                                            Kind::Bullet | Kind::Ordered => {
                                                let ind = 26.0 * z * level as f32;
                                                ui.add_space(ind);
                                                let mw = 24.0 * z;
                                                if let Some(checked) = task {
                                                    let marker = if checked {
                                                        icons::CHECK_SQUARE
                                                    } else {
                                                        icons::SQUARE
                                                    };
                                                    ui.allocate_ui_with_layout(egui::vec2(mw, base_pt * pxpt * 1.25), Layout::right_to_left(Align::Min), |ui| {
                                                        if ui
                                                            .add(egui::Label::new(RichText::new(marker).size(base_pt * pxpt).color(Color32::from_rgb(50, 105, 200))).sense(Sense::click()))
                                                            .on_hover_text(t(l, "task_toggle"))
                                                            .clicked()
                                                        {
                                                            toggle_task = Some(i);
                                                        }
                                                    });
                                                } else {
                                                    let marker = if kind == Kind::Ordered { format!("{}.", nums[i]) } else { "•".to_string() };
                                                    ui.allocate_ui_with_layout(egui::vec2(mw, base_pt * pxpt * 1.25), Layout::right_to_left(Align::Min), |ui| {
                                                        ui.label(RichText::new(marker).size(base_pt * pxpt).color(Color32::BLACK));
                                                    });
                                                }
                                                ui.add_space(6.0 * z);
                                                used = ind + mw + 6.0 * z;
                                            }
                                            Kind::Quote => {
                                                ui.add_space(20.0 * z);
                                                used = 20.0 * z;
                                            }
                                            Kind::Para => {
                                                if let Some(label) = &footnote {
                                                    if !footnote_cont {
                                                        let r = ui.label(RichText::new(format!("[^{label}]: ")).size(base_pt * pxpt * 0.85).color(Color32::from_gray(110)));
                                                        used += r.rect.width();
                                                    }
                                                }
                                            }
                                            _ => {}
                                        }
                                        edit(ui, content_w - used);
                                    })
                                };
                                if kind == Kind::Code {
                                    let m = (6.0 * z).min(100.0) as i8;
                                    let lang_label: String = if blk_lang.is_empty() { t(l, "plain_text").to_string() } else { highlight::find(&blk_lang).map(|s| s.name.to_string()).unwrap_or_else(|| blk_lang.clone()) };
                                    egui::Frame::new().fill(Color32::from_gray(243)).stroke(Stroke::new(1.0_f32, Color32::from_gray(215))).corner_radius(4.0).inner_margin(egui::Margin::same(m)).show(ui, |ui| {
                                        ui.set_width(content_w - 2.0 * m as f32 - 2.0);
                                        ui.horizontal(|ui| {
                                            egui::ComboBox::from_id_salt(("code_lang", uid)).selected_text(RichText::new(lang_label).size(11.0 * z.max(0.8))).width(130.0).show_ui(ui, |ui| {
                                                egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                                                    if ui
                                                        .selectable_label(
                                                            blk_lang.is_empty(),
                                                            icons::with_label(
                                                                icons::CODE,
                                                                t(l, "plain_text"),
                                                            ),
                                                        )
                                                        .clicked()
                                                    {
                                                        acts.push(BlockAct::SetLang(
                                                            i,
                                                            String::new(),
                                                        ));
                                                    }
                                                    for name in &lang_names {
                                                        if ui
                                                            .selectable_label(
                                                                highlight::find(&blk_lang)
                                                                    .map(|s| s.name)
                                                                    == Some(*name),
                                                                icons::with_label(
                                                                    icons::CODE,
                                                                    name,
                                                                ),
                                                            )
                                                            .clicked()
                                                        {
                                                            acts.push(BlockAct::SetLang(
                                                                i,
                                                                name.to_string(),
                                                            ));
                                                        }
                                                    }
                                                });
                                            });
                                        });
                                        ui.add_space(2.0 * z);
                                        row(ui, &mut edit);
                                    });
                                } else {
                                    let r = row(ui, &mut edit);
                                    if kind == Kind::Quote {
                                        let rc = r.response.rect;
                                        ui.painter().vline(rc.left() + 6.0 * z, rc.y_range(), Stroke::new(3.0 * z, Color32::from_gray(180)));
                                    }
                                }
                                if let Some(ti) = toggle_task.take() {
                                    acts.push(BlockAct::ToggleTask(ti));
                                }
                                ui.add_space(match kind {
                                    Kind::Heading(_) => 4.0 * z,
                                    Kind::Bullet | Kind::Ordered => 2.0 * z,
                                    _ => 7.0 * z,
                                } + blk_space as f32 * z);
                                let Some(output) = out else { continue };
                                rects.push((uid, output.response.rect));
                                if let Some((lo, hi)) = self.selection_span(i) {
                                    paint_doc_selection(ui, &output, lo, hi);
                                }
                                if self.scroll_to_uid == Some(uid) {
                                    self.scroll_to_uid = None;
                                    ui.scroll_to_rect(
                                        output.response.rect.expand2(egui::vec2(0.0, 40.0)),
                                        Some(Align::Center),
                                    );
                                }
                                if had_pending && pf.is_none() {
                                    self.pending = None;
                                }
                                any_text_change |= text_changed;
                                let resp = &output.response;
                                if resp.has_focus() {
                                    new_active = Some(uid);
                                    if let Some(r) = output.cursor_range {
                                        new_sel = Some((r.secondary.ccursor.index, r.primary.ccursor.index));
                                        let row = output.galley.from_ccursor(r.primary.ccursor).rcursor.row;
                                        self.caret_first_row = row == 0;
                                        self.caret_last_row = row + 1 >= output.galley.rows.len();
                                    }
                                    if let Some((a, b)) = pre {
                                        if a == b && !text_changed {
                                            let galley = &output.galley;
                                            let row_of = |idx: usize| galley.from_ccursor(CCursor::new(idx)).rcursor.row;
                                            let total = self.doc.blocks[i].styles.len();
                                            let key = |k: Key| ctx.input(|inp| inp.key_pressed(k) && !inp.modifiers.shift && !inp.modifiers.command && !inp.modifiers.alt);
                                            if key(Key::ArrowUp) && row_of(b) == 0 && i > 0 {
                                                acts.push(BlockAct::Focus { idx: i - 1, end: true });
                                            } else if key(Key::ArrowLeft) && b == 0 && i > 0 {
                                                acts.push(BlockAct::Focus { idx: i - 1, end: true });
                                            } else if key(Key::ArrowDown) && row_of(b) + 1 >= galley.rows.len() && i + 1 < n {
                                                acts.push(BlockAct::Focus { idx: i + 1, end: false });
                                            } else if key(Key::ArrowRight) && b == total && i + 1 < n {
                                                acts.push(BlockAct::Focus { idx: i + 1, end: false });
                                            }
                                        }
                                    }
                                }
                                if resp.clicked() && ctx.input(|inp| inp.modifiers.command) {
                                    if let Some(r) = output.cursor_range {
                                        let styles = &self.doc.blocks[i].styles;
                                        let idx = r.primary.ccursor.index;
                                        let link = styles.get(idx).map(|f| f.link).filter(|k| *k != 0).or_else(|| idx.checked_sub(1).and_then(|k| styles.get(k)).map(|f| f.link).filter(|k| *k != 0));
                                        if let Some(k) = link {
                                            let url = self.doc.link_url(k).to_string();
                                            if let Some(anchor) = url.strip_prefix('#') {
                                                if let Some(uid) =
                                                    self.heading_uid_by_anchor(anchor)
                                                {
                                                    jump_link = Some(uid);
                                                }
                                            } else {
                                                open_url = Some(url);
                                            }
                                        }
                                    }
                                }
                            }
                            if let Some(band) = active_band.take() {
                                let rect = close_zone_band(
                                    ui,
                                    band,
                                    content_left,
                                    content_w,
                                    z,
                                );
                                #[cfg(test)]
                                dbg_zone_bands.push((band.zone, rect));
                            }
                            content_end = ui.cursor().top();
                        });
                    });
                    ui.add_space(margin);
                    });
                });
                frame_rect = fr.response.rect;
            });
            ui.add_space(pad + 16.0);
            // Cabecera y pie de página dibujados en los márgenes de cada página.
            if let Some((hf_title, hf_date)) = &hf_preview {
                let page_h_px = ph * pxmm;
                let content_h = (frame_rect.height() - 2.0 * margin).max(0.0);
                let page_content = (ph - 2.0 * st.margin_mm).max(10.0) * pxmm;
                let total_pages = ((content_h / page_content).ceil() as usize).max(1);
                let font = FontId::proportional((9.0 * pxpt).max(8.0));
                let color = Color32::from_rgb(102, 102, 102);
                let edge_px = (st.margin_mm * 0.35).clamp(2.0, 12.0) * pxmm;
                let line_px = 12.0 * z;
                let painter = ui.painter();
                // En las páginas siguientes se repite una vista previa textual de la
                // cabecera/pie (la página 1 ya muestra los bloques editables en la hoja).
                let rich_header = self.doc.has_rich_header();
                let rich_footer = self.doc.has_rich_footer();
                let header_tpl = self.doc.effective_header_text();
                let footer_tpl = self.doc.effective_footer_text();
                for p in 0..total_pages {
                    let page_num = p + 1;
                    if !crate::header_footer::visible_on_page(page_num, st.skip_pages) {
                        continue;
                    }
                    let top = frame_rect.top() + p as f32 * page_h_px;
                    let bottom = top + page_h_px;
                    let cx = frame_rect.center().x;
                    if !header_tpl.trim().is_empty() && !(rich_header && p == 0) {
                        let text = crate::header_footer::expand(
                            &header_tpl,
                            page_num,
                            total_pages,
                            hf_title,
                            hf_date,
                        );
                        for (li, line) in text.lines().enumerate() {
                            painter.text(
                                egui::pos2(cx, top + edge_px + li as f32 * line_px),
                                egui::Align2::CENTER_TOP,
                                line,
                                font.clone(),
                                color,
                            );
                        }
                    }
                    if !footer_tpl.trim().is_empty() && !(rich_footer && p == 0) {
                        let text = crate::header_footer::expand(
                            &footer_tpl,
                            page_num,
                            total_pages,
                            hf_title,
                            hf_date,
                        );
                        let n = text.lines().count().max(1) as f32;
                        let y = bottom - edge_px - n * line_px;
                        for (li, line) in text.lines().enumerate() {
                            painter.text(
                                egui::pos2(cx, y + li as f32 * line_px),
                                egui::Align2::CENTER_TOP,
                                line,
                                font.clone(),
                                color,
                            );
                        }
                    }
                }
            }
            // Indicadores aproximados de salto de página
            if page_mode {
                let page_content = (ph - 2.0 * st.margin_mm) * pxmm;
                let mut k = 1.0;
                while frame_rect.top() + margin + k * page_content < frame_rect.bottom() - margin * 0.5 {
                    let y = frame_rect.top() + margin + k * page_content + margin * 0.5;
                    let painter = ui.painter();
                    painter.add(egui::Shape::dashed_line(&[egui::pos2(frame_rect.left(), y), egui::pos2(frame_rect.right(), y)], Stroke::new(1.0_f32, Color32::from_rgb(120, 160, 220)), 6.0, 4.0));
                    painter.text(egui::pos2(frame_rect.right() - 6.0, y - 2.0), egui::Align2::RIGHT_BOTTOM, format!("{}", k as usize + 1), FontId::proportional(11.0), Color32::from_rgb(120, 160, 220));
                    k += 1.0;
                }
            }
        });
        self.content_h = (frame_rect.height() - 2.0 * margin).max(0.0);
        self.block_rects = rects;
        self.content_end = content_end;
        #[cfg(test)]
        {
            self.dbg_zone_bands = dbg_zone_bands;
        }
        if let Some(p) = bg_click {
            self.focus_at(p);
        }
        if let Some(uid) = jump_link {
            self.jump_to_uid(uid);
        }
        self.sheet_rect = frame_rect;

        if let Some(u) = open_url {
            ctx.open_url(egui::OpenUrl::new_tab(u));
        }
        if forced {
            // El foco acaba de moverse por código: la selección real se leerá en el siguiente fotograma.
            new_active = None;
            new_sel = None;
        }
        if let Some(u) = new_active {
            if Some(u) == self.active {
                if let Some(s) = new_sel {
                    if s != self.sel
                        && matches!(self.pending, Some((pu, _)) if pu == u)
                        && !any_text_change
                    {
                        self.pending = None;
                    }
                }
            }
            self.active = Some(u);
        }
        if let Some(s) = new_sel {
            self.sel = s;
        }
        if any_text_change {
            self.begin_change(false);
        }
        self.apply_block_actions(acts);
        if let Some(z) = remove_zone {
            self.remove_zone(z);
        }
        self.caret_fmt = self.compute_caret_fmt();
    }
}

/// Pinta un fondo translúcido sobre el rango de caracteres `[lo, hi)` de la galería.
fn paint_doc_selection(ui: &Ui, output: &egui::text_edit::TextEditOutput, lo: usize, hi: usize) {
    let galley = &output.galley;
    let mut painter = ui.painter().with_clip_rect(output.text_clip_rect);
    let color = Color32::from_rgba_unmultiplied(40, 110, 220, 70);
    let base = output.galley_pos;
    let mut off = 0usize;
    for row in &galley.rows {
        let n = row.glyphs.len();
        let inc_nl = row.ends_with_newline as usize;
        let row_start = off;
        let row_end = off + n + inc_nl;
        let a = lo.max(row_start);
        let b = hi.min(row_end);
        if a < b {
            let x_at = |idx: usize| -> f32 {
                if idx <= row_start {
                    row.rect.left()
                } else if idx >= off + n {
                    row.rect.right()
                } else {
                    row.glyphs[idx - row_start].logical_rect().left()
                }
            };
            let x0 = x_at(a);
            let x1 = if b >= off + n {
                row.rect.right()
            } else {
                x_at(b)
            };
            let rect = egui::Rect::from_min_max(
                base + egui::vec2(x0, row.rect.top()),
                base + egui::vec2(x1.max(x0 + 2.0), row.rect.bottom()),
            );
            painter.rect_filled(rect, 0.0, color);
        }
        off = row_end;
    }
}

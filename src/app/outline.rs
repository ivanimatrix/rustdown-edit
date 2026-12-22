//! Panel de navegación por encabezados (Fase 6: índice/navegación, parcial).

use super::*;
use crate::i18n::t;
use crate::icons;
use egui::{Align, Layout, RichText};

impl App {
    /// Encabezados del documento como `(uid, nivel 1-6, texto de la primera línea)`.
    pub(super) fn headings(&self) -> Vec<(u64, u8, String)> {
        self.doc
            .blocks
            .iter()
            .filter(|b| b.zone == Zone::Body)
            .filter_map(|b| match b.kind {
                Kind::Heading(n) => Some((
                    b.uid,
                    n.clamp(1, 6),
                    b.text.lines().next().unwrap_or("").to_string(),
                )),
                _ => None,
            })
            .collect()
    }

    /// Busca el bloque de encabezado cuyo ancla GFM única coincide con `anchor`.
    pub(super) fn heading_uid_by_anchor(&self, anchor: &str) -> Option<u64> {
        let mut used = std::collections::HashMap::new();
        for b in self.doc.body_blocks() {
            if matches!(b.kind, Kind::Heading(_)) {
                let id = crate::markdown::unique_heading_id(
                    b.text.lines().next().unwrap_or(""),
                    &mut used,
                );
                if id == anchor {
                    return Some(b.uid);
                }
            }
        }
        None
    }

    pub(super) fn jump_to_uid(&mut self, uid: u64) {
        let Some(b) = self.doc.blocks.iter().find(|b| b.uid == uid) else {
            return;
        };
        let text = b.text.lines().next().unwrap_or("").to_string();
        self.focus_uid(uid, 0, 0);
        self.scroll_to_uid = Some(uid);
        if !text.is_empty() {
            self.status = text;
        }
    }

    pub(super) fn outline_panel(&mut self, ctx: &egui::Context) {
        if !self.show_outline {
            return;
        }
        let l = self.lang;
        let mut jump: Option<u64> = None;
        let mut toggle_find = false;
        let mut do_toc = false;
        let mut collapse = false;
        egui::SidePanel::left("outline_panel")
            .resizable(true)
            .default_width(240.0)
            .min_width(170.0)
            .max_width(340.0)
            .frame(
                egui::Frame::side_top_panel(&ctx.style())
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .stroke(egui::Stroke::NONE),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.strong(t(l, "navigator"));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .small_button(icons::COLLAPSE_LEFT)
                            .on_hover_text(t(l, "navigator"))
                            .clicked()
                        {
                            collapse = true;
                        }
                    });
                });
                ui.add_space(4.0);
                let hs = self.headings();
                if hs.is_empty() {
                    ui.label(RichText::new(t(l, "no_headings")).weak());
                } else {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for (uid, level, text) in hs {
                                let indent = 12.0 * level.saturating_sub(1) as f32;
                                ui.horizontal(|ui| {
                                    ui.add_space(indent);
                                    let label = if text.is_empty() {
                                        t(l, "no_title").to_string()
                                    } else {
                                        text
                                    };
                                    let size = (16.0 - level as f32).clamp(11.0, 15.0);
                                    let strong = level <= 2;
                                    let mut rt = RichText::new(icons::with_label(
                                        icons::HEADING,
                                        &label,
                                    ))
                                    .size(size);
                                    if strong {
                                        rt = rt.strong();
                                    }
                                    if ui.selectable_label(false, rt).clicked() {
                                        jump = Some(uid);
                                    }
                                });
                            }
                        });
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui
                        .button(icons::with_label(icons::TOC, t(l, "insert_toc")))
                        .clicked()
                    {
                        do_toc = true;
                    }
                    if ui
                        .button(icons::with_label(icons::FIND, t(l, "find_replace")))
                        .clicked()
                    {
                        toggle_find = true;
                    }
                });
            });
        if collapse {
            self.show_outline = false;
        }
        if let Some(uid) = jump {
            self.jump_to_uid(uid);
        }
        if toggle_find {
            self.open_find();
        }
        if do_toc {
            self.insert_toc();
        }
    }

    /// Inserta en el cursor (o al principio) un índice estático generado a partir de
    /// los encabezados actuales, con enlaces internos `#ancla` compatibles con la
    /// exportación HTML. Es una edición estructural reversible con Undo/Redo.
    pub(super) fn insert_toc(&mut self) {
        let l = self.lang;
        let headings: Vec<(u8, String)> = self
            .doc
            .blocks
            .iter()
            .filter_map(|b| match b.kind {
                Kind::Heading(n) => Some((
                    n.clamp(1, 6),
                    b.text.lines().next().unwrap_or("").to_string(),
                )),
                _ => None,
            })
            .collect();
        if headings.is_empty() {
            self.status = t(l, "no_headings").to_string();
            return;
        }
        let mut used = std::collections::HashMap::new();
        let mut toc: Vec<Block> = vec![];
        let mut title = Block::from_text(Kind::Para, t(l, "toc_title"));
        for st in &mut title.styles {
            st.bold = true;
        }
        toc.push(title);
        for (level, text) in headings {
            let id = crate::markdown::unique_heading_id(&text, &mut used);
            let link = self.doc.link_id(&format!("#{id}"));
            let mut item = Block::from_text(
                Kind::Bullet,
                if text.is_empty() {
                    t(l, "no_title")
                } else {
                    &text
                },
            );
            item.level = level.saturating_sub(1).min(8);
            for st in &mut item.styles {
                st.link = link;
            }
            toc.push(item);
        }
        self.begin_change(true);
        let at = match self.active_idx() {
            Some(i) if self.doc.blocks[i].zone == Zone::Body => i + 1,
            _ => self.doc.body_insert_index(),
        };
        self.doc.blocks.splice(at..at, toc);
    }
}

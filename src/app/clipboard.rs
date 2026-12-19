//! Portapapeles enriquecido (texto/Markdown/HTML), pegar sin formato y selección
//! multi-bloque con teclado (Fase 2).

use super::*;
use crate::i18n::t;
use crate::range::{block_char_len, DocRange, Pos};
use egui::{Event, Id};

fn plain_block(text: &str, f: Fmt) -> Vec<Block> {
    if text.is_empty() {
        return vec![];
    }
    let mut b = Block::from_text(Kind::Para, text);
    for st in &mut b.styles {
        *st = f;
    }
    vec![b]
}

impl App {
    /// Bloque de nivel superior que tiene el foco de edición real (no diálogos ni celdas).
    pub(super) fn top_focus_uid(&self, ctx: &egui::Context) -> Option<u64> {
        let u = self.active?;
        let id = Id::new(("blk", u));
        ctx.memory(|m| m.has_focus(id)).then_some(u)
    }

    fn selection_range(&self) -> Option<DocRange> {
        if let Some(r) = self.doc_sel {
            if !r.collapsed() && self.doc.range_parts(r.anchor, r.head).is_some() {
                return Some(r);
            }
        }
        let i = self.active_idx()?;
        let b = &self.doc.blocks[i];
        let (lo, hi) = (self.sel.0.min(self.sel.1), self.sel.0.max(self.sel.1));
        if lo >= hi || hi > b.styles.len() {
            return None;
        }
        Some(DocRange::new(Pos::new(b.uid, lo), Pos::new(b.uid, hi)))
    }

    /// Parte de la selección multi-bloque que cae dentro del bloque `bi`, en caracteres.
    pub(super) fn selection_span(&self, bi: usize) -> Option<(usize, usize)> {
        let r = self.doc_sel?;
        if r.collapsed() {
            return None;
        }
        let ((i0, lo), (i1, hi)) = self.doc.range_parts(r.anchor, r.head)?;
        if bi < i0 || bi > i1 {
            return None;
        }
        let len = block_char_len(&self.doc.blocks[bi]);
        let a = if bi == i0 { lo } else { 0 };
        let z = if bi == i1 { hi } else { len };
        (a < z).then_some((a, z))
    }

    fn copy_to_system(&mut self, ctx: &egui::Context, clip: &crate::clip::Clip) {
        if !os_set_html(&clip.html, &clip.plain) {
            ctx.copy_text(clip.plain.clone());
        }
    }

    /// Copia o corta la selección actual (multi-bloque o de un solo bloque) en los tres formatos.
    pub(super) fn copy_selection(&mut self, ctx: &egui::Context, cut: bool) -> bool {
        let Some(range) = self.selection_range() else {
            return false;
        };
        let Some(((i0, lo), (i1, hi))) = self.doc.range_parts(range.anchor, range.head) else {
            return false;
        };
        let clip = if i0 == i1 {
            crate::clip::clip_block(&self.doc, i0, lo, hi)
        } else {
            crate::clip::clip_range(&self.doc, range.anchor, range.head)
        };
        let Some(clip) = clip else {
            return false;
        };
        self.copy_to_system(ctx, &clip);
        self.rich_clip = Some(clip);
        if cut {
            self.begin_change(true);
            let pos = self.doc.replace_range(range.anchor, range.head, vec![]);
            self.doc_sel = None;
            if let Some(p) = pos {
                self.set_cursor_after(p);
            }
            self.status = t(self.lang, "cut_ok").to_string();
        } else {
            self.status = t(self.lang, "copied").to_string();
        }
        true
    }

    pub(super) fn set_cursor_after(&mut self, pos: Pos) {
        self.active = Some(pos.uid);
        self.sel = (pos.ch, pos.ch);
        self.focus_req = Some((pos.uid, pos.ch, pos.ch));
        self.pending = None;
        self.active_cell = None;
        self.doc_sel = None;
    }

    /// Remapea las tablas de fuentes/enlaces de bloques externos al documento actual
    /// y les asigna uids nuevos.
    fn import_blocks(
        &mut self,
        blocks: &mut [Block],
        fonts: &[String],
        links: &[String],
        raw_tags: &[String],
    ) {
        let mut font_map = vec![0u16; fonts.len()];
        for (i, name) in fonts.iter().enumerate().skip(1) {
            font_map[i] = self.doc.font_id(name);
        }
        let mut link_map = vec![0u16; links.len()];
        for (i, url) in links.iter().enumerate().skip(1) {
            link_map[i] = self.doc.link_id(url);
        }
        let mut raw_map = vec![0u16; raw_tags.len()];
        for (i, raw) in raw_tags.iter().enumerate().skip(1) {
            raw_map[i] = self.doc.raw_id(raw);
        }
        fn remap(b: &mut Block, fm: &[u16], lm: &[u16], rm: &[u16]) {
            for f in &mut b.styles {
                if f.font != 0 {
                    f.font = *fm.get(f.font as usize).unwrap_or(&0);
                }
                if f.link != 0 {
                    f.link = *lm.get(f.link as usize).unwrap_or(&0);
                }
                if f.raw != 0 {
                    f.raw = *rm.get(f.raw as usize).unwrap_or(&0);
                }
            }
            if let Some(t) = &mut b.table {
                for row in &mut t.rows {
                    for c in row {
                        remap(c, fm, lm, rm);
                    }
                }
            }
        }
        for b in blocks.iter_mut() {
            remap(b, &font_map, &link_map, &raw_map);
            b.renew_uids();
        }
    }

    /// Parsea Markdown externo y lo importa al documento actual.
    fn import_markdown(&mut self, md: &str) -> Vec<Block> {
        let foreign = crate::markdown::parse(md);
        let mut blocks = foreign.blocks;
        self.import_blocks(
            &mut blocks,
            &foreign.fonts,
            &foreign.links,
            &foreign.raw_tags,
        );
        blocks
    }

    /// Pega texto/HTML/Markdown sustituyendo la selección (multi-bloque o de un bloque).
    /// Con `plain_only` ignora el formato enriquecido y usa el formato del cursor.
    pub(super) fn paste_content(
        &mut self,
        text: String,
        html: Option<String>,
        plain_only: bool,
    ) -> bool {
        let Some(active_i) = self.active_idx() else {
            return false;
        };
        let range = if let Some(r) = self.doc_sel.filter(|r| !r.collapsed()) {
            r
        } else {
            let b = &self.doc.blocks[active_i];
            let (lo, hi) = (self.sel.0.min(self.sel.1), self.sel.0.max(self.sel.1));
            let lo = lo.min(b.styles.len());
            let hi = hi.min(b.styles.len()).max(lo);
            DocRange::new(Pos::new(b.uid, lo), Pos::new(b.uid, hi))
        };
        let mut fmt = self.current_fmt();
        if let Some(((i0, lo), _)) = self.doc.range_parts(range.anchor, range.head) {
            if let Some(f) = self.doc.blocks.get(i0).and_then(|b| b.styles.get(lo)) {
                fmt = *f;
            }
        }
        let blocks: Vec<Block> = if plain_only {
            plain_block(&text, fmt)
        } else if let Some(clip) = self
            .rich_clip
            .clone()
            .filter(|c| c.plain == text || c.markdown == text)
        {
            let mut blocks = if clip.inline {
                clip.blocks
                    .into_iter()
                    .take(1)
                    .map(|mut b| {
                        b.kind = Kind::Para;
                        b.table = None;
                        b.image = None;
                        b
                    })
                    .collect()
            } else {
                clip.blocks
            };
            self.import_blocks(&mut blocks, &clip.fonts, &clip.links, &clip.raw_tags);
            blocks
        } else if let Some(html) = html.filter(|h| !h.trim().is_empty()) {
            let md = crate::clip::html_to_markdown(&html);
            if md.trim().is_empty() {
                plain_block(&text, fmt)
            } else {
                self.import_markdown(&md)
            }
        } else {
            plain_block(&text, fmt)
        };
        if blocks.is_empty() {
            return false;
        }
        self.begin_change(true);
        let Some(pos) = self.doc.replace_range(range.anchor, range.head, blocks) else {
            return false;
        };
        self.set_cursor_after(pos);
        self.status = t(
            self.lang,
            if plain_only { "pasted_plain" } else { "pasted" },
        )
        .to_string();
        true
    }

    /// Pega desde el portapapeles del sistema (variante para atajos de teclado).
    pub(super) fn paste_from_system(&mut self, ctx: &egui::Context, plain_only: bool) -> bool {
        if self.top_focus_uid(ctx).is_none() && self.doc_sel.is_none() {
            return false;
        }
        let text = os_get_text().or_else(|| self.rich_clip.as_ref().map(|c| c.plain.clone()));
        let html = if plain_only { None } else { os_get_html() };
        match text {
            Some(t) => self.paste_content(t, html, plain_only),
            None => false,
        }
    }

    /// Procesa eventos `Copy`/`Cut`/`Paste` de egui antes de renderizar el editor.
    pub(super) fn clipboard_events(&mut self, ctx: &egui::Context) {
        if self.source_mode {
            return;
        }
        let focus = self.top_focus_uid(ctx).is_some() || self.doc_sel.is_some();
        if !focus {
            return;
        }
        let events = ctx.input(|i| i.events.clone());
        let copy = events.iter().any(|e| matches!(e, Event::Copy));
        let cut = events.iter().any(|e| matches!(e, Event::Cut));
        let pastes: Vec<String> = events
            .iter()
            .filter_map(|e| match e {
                Event::Paste(s) => Some(s.clone()),
                _ => None,
            })
            .collect();
        if !copy && !cut && pastes.is_empty() {
            return;
        }
        let modifiers = ctx.input(|i| i.modifiers);
        ctx.input_mut(|i| {
            i.events
                .retain(|e| !matches!(e, Event::Copy | Event::Cut | Event::Paste(_)));
        });
        if cut {
            self.copy_selection(ctx, true);
        } else if copy {
            self.copy_selection(ctx, false);
        }
        for p in pastes {
            let plain_only = modifiers.shift || modifiers.alt;
            let html = if plain_only { None } else { os_get_html() };
            self.paste_content(p, html, plain_only);
        }
    }

    fn delete_doc_selection(&mut self, range: DocRange) {
        self.begin_change(true);
        let pos = self.doc.replace_range(range.anchor, range.head, vec![]);
        self.doc_sel = None;
        if let Some(p) = pos {
            self.set_cursor_after(p);
        }
        self.status = t(self.lang, "deleted_selection").to_string();
    }

    /// Teclado de la selección multi-bloque: Ctrl+A, Shift+flechas, borrado y escritura.
    /// Se llama al inicio de `editor_ui`, antes de que los `TextEdit` consuman eventos.
    pub(super) fn multi_selection_input(&mut self, ctx: &egui::Context) {
        let top_focus = self.top_focus_uid(ctx).is_some();
        if self.doc_sel.is_some() {
            if ctx.input(|i| i.pointer.any_pressed()) || take_key(ctx, Key::Escape, false, false) {
                self.doc_sel = None;
            }
        }
        if !top_focus && self.doc_sel.is_none() {
            return;
        }

        // Ctrl+A selecciona todo el documento.
        if top_focus && self.doc_sel.is_none() && take_key(ctx, Key::A, false, true) {
            if let (Some(first), Some(last)) = (self.doc.blocks.first(), self.doc.blocks.last()) {
                let start = Pos::new(first.uid, 0);
                let end = Pos::new(last.uid, block_char_len(last));
                if start != end {
                    self.doc_sel = Some(DocRange::new(start, end));
                    self.active = Some(end.uid);
                    self.sel = (end.ch, end.ch);
                    self.focus_req = Some((end.uid, end.ch, end.ch));
                    self.pending = None;
                }
            }
            return;
        }

        // Shift + flechas: iniciar o extender la selección entre bloques.
        let multi = self.doc_sel;
        let head_opt: Option<Pos> = if let Some(r) = multi {
            Some(r.head)
        } else if top_focus && self.sel.0 == self.sel.1 {
            self.active_idx().map(|i| {
                let b = &self.doc.blocks[i];
                Pos::new(b.uid, self.sel.0.min(block_char_len(b)))
            })
        } else {
            None
        };
        if let Some(head) = head_opt {
            if let Some((hi, hch)) = self.doc.resolve_pos(head) {
                let nblk = self.doc.blocks.len();
                let active_sel = multi.is_some();
                let has = |k: Key| {
                    ctx.input(|i| {
                        i.events.iter().any(|e| {
                            matches!(e, Event::Key { key, pressed: true, modifiers, .. }
                                if *key == k
                                    && modifiers.shift
                                    && !modifiers.command
                                    && !modifiers.alt)
                        })
                    })
                };
                let cur_len = block_char_len(&self.doc.blocks[hi]);
                let mut new_head: Option<Pos> = None;
                let mut consume: Option<Key> = None;
                if has(Key::ArrowLeft) && (active_sel || (hch == 0 && hi > 0)) {
                    consume = Some(Key::ArrowLeft);
                    if hch > 0 {
                        new_head = Some(Pos::new(self.doc.blocks[hi].uid, hch - 1));
                    } else if hi > 0 {
                        let p = &self.doc.blocks[hi - 1];
                        new_head = Some(Pos::new(p.uid, block_char_len(p)));
                    } else {
                        new_head = Some(Pos::new(self.doc.blocks[hi].uid, 0));
                    }
                } else if has(Key::ArrowRight) && (active_sel || (hch >= cur_len && hi + 1 < nblk))
                {
                    consume = Some(Key::ArrowRight);
                    if hch < cur_len {
                        new_head = Some(Pos::new(self.doc.blocks[hi].uid, hch + 1));
                    } else if hi + 1 < nblk {
                        new_head = Some(Pos::new(self.doc.blocks[hi + 1].uid, 0));
                    } else {
                        new_head = Some(Pos::new(self.doc.blocks[hi].uid, cur_len));
                    }
                } else if has(Key::ArrowUp) && (active_sel || (self.caret_first_row && hi > 0)) {
                    consume = Some(Key::ArrowUp);
                    if hi > 0 {
                        let p = &self.doc.blocks[hi - 1];
                        new_head = Some(Pos::new(p.uid, hch.min(block_char_len(p))));
                    } else {
                        new_head = Some(Pos::new(self.doc.blocks[hi].uid, 0));
                    }
                } else if has(Key::ArrowDown)
                    && (active_sel || (self.caret_last_row && hi + 1 < nblk))
                {
                    consume = Some(Key::ArrowDown);
                    if hi + 1 < nblk {
                        let p = &self.doc.blocks[hi + 1];
                        new_head = Some(Pos::new(p.uid, hch.min(block_char_len(p))));
                    } else {
                        new_head = Some(Pos::new(self.doc.blocks[hi].uid, hch));
                    }
                }
                if let Some(k) = consume {
                    let _ = take_key(ctx, k, true, false);
                }
                if let Some(nh) = new_head {
                    let anchor = multi.map(|r| r.anchor).unwrap_or(head);
                    if anchor == nh {
                        self.doc_sel = None;
                    } else {
                        self.doc_sel = Some(DocRange::new(anchor, nh));
                    }
                    self.active = Some(nh.uid);
                    self.sel = (nh.ch, nh.ch);
                    self.focus_req = Some((nh.uid, nh.ch, nh.ch));
                    self.pending = None;
                    return;
                }
            }
        }

        // Con selección multi-bloque activa: borrar, Enter, escribir o cancelar.
        if let Some(range) = self.doc_sel {
            if take_key(ctx, Key::Backspace, false, false)
                || take_key(ctx, Key::Delete, false, false)
                || take_key(ctx, Key::Enter, false, false)
            {
                self.delete_doc_selection(range);
                return;
            }
            let text: String = ctx.input_mut(|i| {
                let mut s = String::new();
                i.events.retain(|e| {
                    if let Event::Text(t) = e {
                        if !t.is_empty() && !t.chars().all(|c| c.is_control()) {
                            s.push_str(t);
                            return false;
                        }
                    }
                    true
                });
                s
            });
            if !text.is_empty() {
                let fmt = self.current_fmt();
                let mut b = Block::from_text(Kind::Para, &text);
                b.styles.iter_mut().for_each(|f| *f = fmt);
                self.begin_change(true);
                let pos = self.doc.replace_range(range.anchor, range.head, vec![b]);
                if let Some(p) = pos {
                    self.set_cursor_after(p);
                }
                return;
            }
            let nav = ctx.input(|i| {
                i.events.iter().any(|e| {
                    matches!(e, Event::Key { key, pressed: true, modifiers, .. }
                        if !modifiers.shift
                            && !modifiers.command
                            && matches!(key, Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown | Key::Home | Key::End))
                })
            });
            if nav {
                self.doc_sel = None;
            }
        }
    }
}

// ───────────── portapapeles del sistema (arboard, solo en ejecución real) ─────────────

#[cfg(not(test))]
fn os_set_html(html: &str, plain: &str) -> bool {
    if let Ok(mut c) = arboard::Clipboard::new() {
        let _ = c.set_html(html.to_string(), Some(plain.to_string()));
        return true;
    }
    false
}

#[cfg(test)]
fn os_set_html(_html: &str, _plain: &str) -> bool {
    false
}

#[cfg(not(test))]
fn os_get_text() -> Option<String> {
    arboard::Clipboard::new().ok()?.get_text().ok()
}

#[cfg(test)]
fn os_get_text() -> Option<String> {
    None
}

#[cfg(not(test))]
fn os_get_html() -> Option<String> {
    arboard::Clipboard::new().ok()?.get().html().ok()
}

#[cfg(test)]
fn os_get_html() -> Option<String> {
    None
}

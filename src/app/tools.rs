//! Herramientas documentales (Fase 6): plantillas integradas insertables como bloques
//! reales, con Undo/Redo y sin dependencias externas.

use super::*;
use crate::i18n::t;
use crate::icons;
use crate::range::{block_char_len, Pos};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Template {
    Report,
    Letter,
    Article,
    Minutes,
}

impl Template {
    pub const ALL: [Template; 4] = [
        Template::Report,
        Template::Letter,
        Template::Article,
        Template::Minutes,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Template::Report => "tpl_report",
            Template::Letter => "tpl_letter",
            Template::Article => "tpl_article",
            Template::Minutes => "tpl_minutes",
        }
    }

    pub fn from_key(key: &str) -> Option<Template> {
        Template::ALL.into_iter().find(|t| t.key() == key)
    }

    pub fn icon(self) -> &'static str {
        match self {
            Template::Report => icons::TEMPLATE_REPORT,
            Template::Letter => icons::TEMPLATE_LETTER,
            Template::Article => icons::TEMPLATE_ARTICLE,
            Template::Minutes => icons::TEMPLATE_MINUTES,
        }
    }
}

fn para(text: &str) -> Block {
    Block::from_text(Kind::Para, text)
}

fn styled_para(text: &str, f: Fmt) -> Block {
    let mut b = Block::from_text(Kind::Para, text);
    for st in &mut b.styles {
        *st = f;
    }
    b
}

fn heading(level: u8, text: &str) -> Block {
    Block::from_text(Kind::Heading(level.clamp(1, 6)), text)
}

impl App {
    /// Construye los bloques de una plantilla en el idioma actual de la interfaz.
    fn template_blocks(&self, tp: Template) -> Vec<Block> {
        let l = self.lang;
        let italic = Fmt {
            italic: true,
            ..Fmt::default()
        };
        match tp {
            Template::Report => vec![
                heading(1, t(l, "tpl_report")),
                styled_para(t(l, "tpl_summary"), italic),
                heading(2, t(l, "tpl_intro")),
                para(""),
                heading(2, t(l, "tpl_body")),
                para(""),
                heading(2, t(l, "tpl_conclusions")),
                para(""),
            ],
            Template::Letter => vec![
                para(t(l, "tpl_date")),
                para(t(l, "tpl_dear")),
                para(""),
                para(t(l, "tpl_regards")),
                para(t(l, "tpl_signature")),
            ],
            Template::Article => vec![
                heading(1, t(l, "tpl_article")),
                styled_para(t(l, "tpl_author"), italic),
                para(""),
                heading(2, t(l, "tpl_intro")),
                para(""),
                heading(2, t(l, "tpl_body")),
                para(""),
                heading(2, t(l, "tpl_conclusions")),
                para(""),
            ],
            Template::Minutes => vec![
                heading(1, t(l, "tpl_minutes")),
                styled_para(t(l, "tpl_date"), italic),
                heading(2, t(l, "tpl_attendees")),
                para(""),
                heading(2, t(l, "tpl_agenda")),
                para(""),
                heading(2, t(l, "tpl_agreements")),
                para(""),
            ],
        }
    }

    /// Inserta una plantilla como bloques reales tras el bloque activo (o al final).
    /// Si el documento es un único párrafo vacío, lo sustituye para no dejar una línea
    /// en blanco inicial. Es una edición reversible con Undo/Redo.
    pub(super) fn insert_template(&mut self, tp: Template) -> bool {
        let blocks = self.template_blocks(tp);
        if blocks.is_empty() {
            return false;
        }
        let blank_doc = self.doc.blocks.len() == 1
            && self.doc.blocks[0].kind == Kind::Para
            && self.doc.blocks[0].text.is_empty()
            && self.doc.blocks[0].footnote.is_none();
        let at = if blank_doc {
            0
        } else if let Some(i) = self.active_idx() {
            if self.doc.blocks[i].zone == Zone::Body {
                i + 1
            } else {
                self.doc.body_insert_index()
            }
        } else {
            self.doc.body_insert_index()
        };
        let first_pos = Pos::new(blocks[0].uid, block_char_len(&blocks[0]));
        self.begin_change(true);
        if blank_doc {
            self.doc.blocks.splice(0..1, blocks);
        } else {
            self.doc.blocks.splice(at..at, blocks);
        }
        self.set_cursor_after(first_pos);
        self.status = format!("{}: {}", t(self.lang, "templates"), t(self.lang, tp.key()));
        true
    }
}

//! Operaciones de rango entre bloques (Fase 2): selección multi-bloque,
//! extracción y sustitución atómicas sobre `Doc`, independientes de egui.

use crate::model::*;

/// Posición en el documento: bloque de nivel superior (`uid`) y desplazamiento en caracteres.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pos {
    pub uid: u64,
    pub ch: usize,
}

impl Pos {
    pub fn new(uid: u64, ch: usize) -> Self {
        Self { uid, ch }
    }
}

/// Selección de documento con ancla y cabeza (pueden estar en cualquier orden).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DocRange {
    pub anchor: Pos,
    pub head: Pos,
}

impl DocRange {
    pub fn new(anchor: Pos, head: Pos) -> Self {
        Self { anchor, head }
    }

    pub fn collapsed(&self) -> bool {
        self.anchor == self.head
    }
}

pub fn block_is_atomic(b: &Block) -> bool {
    b.table.is_some() || b.image.is_some() || b.kind == Kind::Rule
}

pub fn block_char_len(b: &Block) -> usize {
    if block_is_atomic(b) {
        0
    } else {
        b.styles.len()
    }
}

fn is_inline_block(b: &Block) -> bool {
    b.kind == Kind::Para && b.table.is_none() && b.image.is_none()
}

impl Doc {
    fn top_idx(&self, uid: u64) -> Option<usize> {
        self.blocks.iter().position(|b| b.uid == uid)
    }

    /// Resuelve una posición a `(índice de bloque, carácter acotado)`.
    /// Devuelve `None` si `uid` no es un bloque de nivel superior (p. ej. celda de tabla).
    pub fn resolve_pos(&self, p: Pos) -> Option<(usize, usize)> {
        let i = self.top_idx(p.uid)?;
        Some((i, p.ch.min(block_char_len(&self.blocks[i]))))
    }

    /// Extremos ordenados del rango: `((índice inicio, char), (índice fin, char))`.
    pub fn range_parts(&self, a: Pos, b: Pos) -> Option<((usize, usize), (usize, usize))> {
        let pa = self.resolve_pos(a)?;
        let pb = self.resolve_pos(b)?;
        Some(if pa <= pb { (pa, pb) } else { (pb, pa) })
    }

    /// Normaliza una posición (uid real y desplazamiento acotado).
    pub fn clamp_pos(&self, p: Pos) -> Option<Pos> {
        let (i, ch) = self.resolve_pos(p)?;
        Some(Pos::new(self.blocks[i].uid, ch))
    }

    /// Extrae el rango como bloques independientes con sus estilos.
    /// Un rango colapsado produce un vector vacío.
    pub fn extract_range(&self, a: Pos, b: Pos) -> Option<Vec<Block>> {
        let ((i0, lo), (i1, hi)) = self.range_parts(a, b)?;
        if i0 == i1 && lo == hi {
            return Some(vec![]);
        }
        let mut out = Vec::new();
        for i in i0..=i1 {
            let blk = &self.blocks[i];
            if block_is_atomic(blk) {
                out.push(blk.clone());
                continue;
            }
            let blo = if i == i0 { lo } else { 0 };
            let bhi = if i == i1 { hi } else { blk.styles.len() };
            if blo < bhi {
                out.push(blk.slice(blo, bhi));
            }
        }
        Some(out)
    }

    /// Sustituye el contenido del rango por `inserted` y devuelve la posición final del cursor.
    ///
    /// - Un único párrafo en un cursor se inserta en línea conservando el bloque actual.
    /// - Un único párrafo que reemplaza una selección se fusiona con el prefijo/sufijo.
    /// - Varios bloques o bloques estructurales se insertan como bloques nuevos con uid propio.
    /// - La selección que atraviesa bloques fusiona el prefijo del primero con el sufijo del último.
    pub fn replace_range(&mut self, a: Pos, b: Pos, inserted: Vec<Block>) -> Option<Pos> {
        let ((i0, lo), (i1, hi)) = self.range_parts(a, b)?;
        let collapsed = i0 == i1 && lo == hi;
        // Los bloques pegados/insertados heredan la zona del bloque de destino
        // (cuerpo, cabecera o pie), como si se editaran directamente allí.
        let zone = self.blocks[i0].zone;

        // Cursor sobre un bloque atómico: insertar detrás del bloque.
        if collapsed && block_is_atomic(&self.blocks[i0]) {
            if inserted.is_empty() {
                return Some(Pos::new(self.blocks[i0].uid, 0));
            }
            let mut ins = inserted;
            for blk in &mut ins {
                blk.renew_uids();
                blk.zone = zone;
            }
            let pos = ins.last().map(|b| Pos::new(b.uid, block_char_len(b)));
            let at = i0 + 1;
            self.blocks.splice(at..at, ins);
            return Some(pos.unwrap_or(Pos::new(self.blocks[i0].uid, 0)));
        }

        // Inserción en línea de un párrafo en un cursor dentro de un bloque de texto.
        if collapsed && inserted.len() == 1 && is_inline_block(&inserted[0]) {
            let ins = &inserted[0];
            let b = &mut self.blocks[i0];
            let n = ins.text.chars().count();
            let mut styles = ins.styles.clone();
            styles.resize(n, Fmt::default());
            let byte = byte_of_char(&b.text, lo);
            b.text.insert_str(byte, &ins.text);
            b.styles.splice(lo..lo, styles);
            b.shadow = b.text.clone();
            return Some(Pos::new(b.uid, lo + n));
        }

        // Prefijo y sufijo de los bloques de texto en los extremos.
        let mut prefix: Option<Block> = if !block_is_atomic(&self.blocks[i0]) && lo > 0 {
            Some(self.blocks[i0].slice(0, lo))
        } else {
            None
        };
        if let Some(p) = &mut prefix {
            p.uid = self.blocks[i0].uid;
        }
        let mut suffix: Option<Block> =
            if !block_is_atomic(&self.blocks[i1]) && hi < self.blocks[i1].styles.len() {
                Some(self.blocks[i1].slice(hi, self.blocks[i1].styles.len()))
            } else {
                None
            };
        if i1 != i0 {
            if let Some(s) = &mut suffix {
                s.uid = self.blocks[i1].uid;
            }
        }

        let inline_single = inserted.len() == 1 && is_inline_block(&inserted[0]);
        // Un borrado con prefijo y sufijo también fusiona ambos en un solo bloque.
        let merge = inline_single || (inserted.is_empty() && prefix.is_some() && suffix.is_some());
        let mut cursor: Option<Pos> = None;
        let result: Vec<Block> = if merge {
            let (ins_text, mut styles, ins_len) = if let Some(ins) = inserted.first() {
                let n = ins.text.chars().count();
                let mut st = ins.styles.clone();
                st.resize(n, Fmt::default());
                (ins.text.clone(), st, n)
            } else {
                (String::new(), Vec::new(), 0)
            };
            match (prefix.take(), suffix) {
                (Some(mut p), Some(s)) => {
                    let plen = p.styles.len();
                    p.text.push_str(&ins_text);
                    p.styles.extend(styles);
                    p.text.push_str(&s.text);
                    p.styles.extend(s.styles);
                    p.shadow = p.text.clone();
                    cursor = Some(Pos::new(p.uid, plen + ins_len));
                    vec![p]
                }
                (Some(mut p), None) => {
                    let plen = p.styles.len();
                    p.text.push_str(&ins_text);
                    p.styles.extend(styles);
                    p.shadow = p.text.clone();
                    cursor = Some(Pos::new(p.uid, plen + ins_len));
                    vec![p]
                }
                (None, Some(mut s)) => {
                    let mut text = ins_text;
                    text.push_str(&s.text);
                    styles.extend(s.styles);
                    s.text = text;
                    s.styles = styles;
                    s.shadow = s.text.clone();
                    cursor = Some(Pos::new(s.uid, ins_len));
                    vec![s]
                }
                (None, None) => {
                    let mut b = Block::from_text(Kind::Para, &ins_text);
                    b.zone = zone;
                    b.styles = styles;
                    b.shadow = b.text.clone();
                    cursor = Some(Pos::new(b.uid, ins_len));
                    vec![b]
                }
            }
        } else {
            let mut ins = inserted;
            for blk in &mut ins {
                blk.renew_uids();
                blk.zone = zone;
            }
            let mut out = Vec::new();
            if let Some(p) = prefix.take() {
                out.push(p);
            }
            let had_prefix = !out.is_empty();
            let mut ins_last: Option<Pos> = None;
            for blk in ins {
                ins_last = Some(Pos::new(blk.uid, block_char_len(&blk)));
                out.push(blk);
            }
            let suffix_uid = suffix.as_ref().map(|s| s.uid);
            if let Some(s) = suffix {
                out.push(s);
            }
            if out.is_empty() {
                let mut b = Block::new(Kind::Para);
                b.zone = zone;
                cursor = Some(Pos::new(b.uid, 0));
                out.push(b);
            } else if let Some(p) = ins_last {
                cursor = Some(p);
            } else if had_prefix {
                let p = &out[0];
                cursor = Some(Pos::new(p.uid, block_char_len(p)));
            } else if let Some(uid) = suffix_uid {
                cursor = Some(Pos::new(uid, 0));
            } else {
                cursor = Some(Pos::new(out[0].uid, 0));
            }
            out
        };

        self.blocks.splice(i0..=i1, result);
        cursor
    }
}

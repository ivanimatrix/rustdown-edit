//! Búsqueda y reemplazo de texto en el documento (Fase 6, parcial):
//! bloques de texto y celdas de tabla, distinguiendo mayúsculas y con resaltado.

use super::*;
use crate::i18n::t;

/// Coincidencia localizada en un bloque de texto o en una celda de tabla.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct FindMatch {
    pub block: usize,
    pub cell: Option<(usize, usize)>,
    /// Orden dentro del bloque: 0 = texto del bloque, 1+ = celdas en orden de lectura.
    pub cell_order: usize,
    pub lo: usize,
    pub hi: usize,
}

impl FindMatch {
    fn key(&self) -> (usize, usize, usize) {
        (self.block, self.cell_order, self.lo)
    }
}

impl App {
    /// Abre el panel de búsqueda; si hay una selección de una sola línea, la usa como consulta.
    pub(super) fn open_find(&mut self) {
        self.show_find = true;
        if let Some(i) = self.active_idx() {
            let (lo, hi) = (self.sel.0.min(self.sel.1), self.sel.0.max(self.sel.1));
            let b = &self.doc.blocks[i];
            if lo < hi && hi <= b.styles.len() && !b.text.contains('\n') {
                let s: String = b.text.chars().skip(lo).take(hi - lo).collect();
                if !s.is_empty() {
                    self.find_query = s;
                }
            }
        }
    }

    /// Busca coincidencias literales en texto; si regex=true, usa expresiones regulares.
    /// Devuelve pares (inicio, fin) en índices de caracteres.
    pub fn find_matches_in(
        text: &str,
        q: &str,
        case: bool,
        regex_mode: bool,
    ) -> Vec<(usize, usize)> {
        if q.is_empty() {
            return vec![];
        }

        if regex_mode {
            let re = match regex::RegexBuilder::new(q).case_insensitive(!case).build() {
                Ok(r) => r,
                Err(_) => return vec![],
            };
            let mut out = vec![];
            let mut cur_byte = 0;
            let mut cur_char = 0;
            for m in re.find_iter(text) {
                cur_char += text[cur_byte..m.start()].chars().count();
                let match_len = text[m.start()..m.end()].chars().count();
                if match_len > 0 {
                    out.push((cur_char, cur_char + match_len));
                }
                cur_char += match_len;
                cur_byte = m.end();
            }
            return out;
        }

        let nc: Vec<char> = q.chars().collect();
        let hc: Vec<char> = text.chars().collect();
        if nc.is_empty() || nc.len() > hc.len() {
            return vec![];
        }

        let mut out = vec![];
        let mut i = 0;
        while i + nc.len() <= hc.len() {
            if (0..nc.len()).all(|k| {
                let a = hc[i + k];
                let b = nc[k];
                if case {
                    a == b
                } else {
                    a.to_lowercase().next() == b.to_lowercase().next()
                }
            }) {
                out.push((i, i + nc.len()));
                i += nc.len();
            } else {
                i += 1;
            }
        }
        out
    }

    /// Todas las coincidencias del documento (bloques de texto y celdas de tabla),
    /// en orden de lectura.
    pub(crate) fn find_all(&self) -> Vec<FindMatch> {
        let q = self.find_query.clone();
        let mut out = vec![];
        if q.is_empty() {
            return out;
        }
        for (bi, b) in self.doc.blocks.iter().enumerate() {
            if b.kind == Kind::Table {
                if let Some(tb) = &b.table {
                    let ncols = tb.cols().max(1);
                    for (r, row) in tb.rows.iter().enumerate() {
                        for (c, cell) in row.iter().enumerate() {
                            for (lo, hi) in Self::find_matches_in(
                                &cell.text,
                                &q,
                                self.find_case,
                                self.find_regex,
                            ) {
                                out.push(FindMatch {
                                    block: bi,
                                    cell: Some((r, c)),
                                    cell_order: 1 + r * ncols + c,
                                    lo,
                                    hi,
                                });
                            }
                        }
                    }
                }
                continue;
            }
            if !Self::is_text_block(b) {
                continue;
            }
            for (lo, hi) in Self::find_matches_in(&b.text, &q, self.find_case, self.find_regex) {
                out.push(FindMatch {
                    block: bi,
                    cell: None,
                    cell_order: 0,
                    lo,
                    hi,
                });
            }
        }
        out
    }

    fn cell_order_of(&self, bi: usize, r: usize, c: usize) -> usize {
        let ncols = self.doc.blocks[bi]
            .table
            .as_ref()
            .map(|tb| tb.cols().max(1))
            .unwrap_or(1);
        1 + r * ncols + c
    }

    /// Posición actual de búsqueda `(bloque, orden_celda, desplazamiento)` y si está colapsada.
    fn find_cursor_key(&self) -> Option<((usize, usize, usize), bool)> {
        if let Some(i) = self.active_idx() {
            let lo = self.sel.0.min(self.sel.1);
            return Some(((i, 0, lo), self.sel.0 == self.sel.1));
        }
        if let Some((buid, r, c)) = self.active_cell {
            let bi = self.doc.blocks.iter().position(|b| b.uid == buid)?;
            let order = self.cell_order_of(bi, r, c);
            let lo = self.cell_sel.0.min(self.cell_sel.1);
            return Some(((bi, order, lo), self.cell_sel.0 == self.cell_sel.1));
        }
        None
    }

    /// Selecciona la siguiente coincidencia (o la anterior si `backwards`), con vuelta circular.
    pub(super) fn find_next(&mut self, backwards: bool) {
        let matches = self.find_all();
        if matches.is_empty() {
            self.status = t(self.lang, "no_matches").to_string();
            return;
        }
        let cur = self.find_cursor_key();
        let m = if backwards {
            matches
                .iter()
                .rev()
                .find(|m| cur.map(|(key, _)| m.key() < key).unwrap_or(true))
                .or_else(|| matches.last())
        } else {
            matches
                .iter()
                .find(|m| {
                    cur.map(|(key, collapsed)| {
                        if collapsed {
                            m.key() >= key
                        } else {
                            m.key() > key
                        }
                    })
                    .unwrap_or(true)
                })
                .or_else(|| matches.first())
        };
        if let Some(&m) = m {
            if let Some((r, c)) = m.cell {
                let cell_uid = self.doc.blocks[m.block]
                    .table
                    .as_ref()
                    .and_then(|tb| tb.rows.get(r).and_then(|row| row.get(c)))
                    .map(|b| b.uid);
                if let Some(uid) = cell_uid {
                    let buid = self.doc.blocks[m.block].uid;
                    self.focus_cell = Some(uid);
                    self.focus_cell_range = Some((m.lo, m.hi));
                    self.active_cell = Some((buid, r, c));
                    self.cell_sel = (m.lo, m.hi);
                    self.active = None;
                    self.doc_sel = None;
                }
            } else {
                let uid = self.doc.blocks[m.block].uid;
                self.active_cell = None;
                self.focus_uid(uid, m.lo, m.hi);
            }
            self.status = format!(
                "{} {}–{} / {}",
                t(self.lang, "find_match"),
                m.lo + 1,
                m.hi,
                matches.len()
            );
        }
    }

    /// Reemplaza la selección actual si coincide con la consulta; si no, busca la siguiente.
    pub(super) fn replace_current(&mut self) {
        let q = self.find_query.clone();
        let rep = self.replace_query.clone();
        if q.is_empty() {
            return;
        }
        let mut replaced = false;
        // Celda de tabla activa (sin bloque de texto activo).
        if self.active.is_none() {
            if let Some((buid, r, c)) = self.active_cell {
                if let Some(bi) = self.doc.blocks.iter().position(|b| b.uid == buid) {
                    let (lo, hi) = (
                        self.cell_sel.0.min(self.cell_sel.1),
                        self.cell_sel.0.max(self.cell_sel.1),
                    );
                    let cell = self.doc.blocks[bi]
                        .table
                        .as_ref()
                        .and_then(|tb| tb.rows.get(r).and_then(|row| row.get(c)));
                    if let Some(cell) = cell {
                        if lo < hi && hi <= cell.styles.len() {
                            let s: String = cell.text.chars().skip(lo).take(hi - lo).collect();
                            let ms = Self::find_matches_in(&s, &q, self.find_case, self.find_regex);
                            if !ms.is_empty() && ms[0] == (0, hi - lo) {
                                let f = cell.styles.get(lo).copied().unwrap_or_default();
                                self.begin_change(true);
                                if let Some(cell) =
                                    self.doc.blocks[bi].table.as_mut().and_then(|tb| {
                                        tb.rows.get_mut(r).and_then(|row| row.get_mut(c))
                                    })
                                {
                                    cell.replace_range(lo, hi, &rep, f);
                                    let n = rep.chars().count();
                                    let uid = cell.uid;
                                    self.focus_cell = Some(uid);
                                    self.focus_cell_range = Some((lo, lo + n));
                                    self.cell_sel = (lo, lo + n);
                                    replaced = true;
                                }
                            }
                        }
                    }
                }
            }
        } else if let Some(i) = self.active_idx() {
            let (lo, hi) = (self.sel.0.min(self.sel.1), self.sel.0.max(self.sel.1));
            let b = &self.doc.blocks[i];
            if lo < hi && hi <= b.styles.len() && Self::is_text_block(b) {
                let s: String = b.text.chars().skip(lo).take(hi - lo).collect();
                let ms = Self::find_matches_in(&s, &q, self.find_case, self.find_regex);
                if !ms.is_empty() && ms[0] == (0, hi - lo) {
                    let f = b.styles.get(lo).copied().unwrap_or_default();
                    let uid = b.uid;
                    self.begin_change(true);
                    self.doc.blocks[i].replace_range(lo, hi, &rep, f);
                    let n = rep.chars().count();
                    self.focus_req = Some((uid, lo, lo + n));
                    replaced = true;
                }
            }
        }
        if replaced {
            self.status = t(self.lang, "replaced_one").to_string();
        }
        self.find_next(false);
    }

    /// Reemplaza todas las coincidencias (incluidas celdas de tabla); devuelve cuántas reemplazó.
    pub(crate) fn replace_all(&mut self) -> usize {
        let q = self.find_query.clone();
        let rep = self.replace_query.clone();
        if q.is_empty() {
            return 0;
        }
        let mut total = 0usize;
        for bi in 0..self.doc.blocks.len() {
            if self.doc.blocks[bi].kind == Kind::Table {
                let has_any = self.doc.blocks[bi]
                    .table
                    .as_ref()
                    .map(|tb| {
                        tb.rows.iter().any(|row| {
                            row.iter().any(|cell| {
                                !Self::find_matches_in(
                                    &cell.text,
                                    &q,
                                    self.find_case,
                                    self.find_regex,
                                )
                                .is_empty()
                            })
                        })
                    })
                    .unwrap_or(false);
                if !has_any {
                    continue;
                }
                if total == 0 {
                    self.begin_change(true);
                }
                if let Some(tb) = self.doc.blocks[bi].table.as_mut() {
                    for row in tb.rows.iter_mut() {
                        for cell in row.iter_mut() {
                            // Para reemplazar, usamos reversed para no romper índices
                            let ms: Vec<(usize, usize)> = Self::find_matches_in(
                                &cell.text,
                                &q,
                                self.find_case,
                                self.find_regex,
                            )
                            .into_iter()
                            .rev()
                            .collect();
                            for (lo, hi) in ms {
                                let f = cell.styles.get(lo).copied().unwrap_or_default();
                                cell.replace_range(lo, hi, &rep, f);
                                total += 1;
                            }
                        }
                    }
                }
                continue;
            }
            if !Self::is_text_block(&self.doc.blocks[bi]) {
                continue;
            }
            let ms: Vec<(usize, usize)> = Self::find_matches_in(
                &self.doc.blocks[bi].text,
                &q,
                self.find_case,
                self.find_regex,
            )
            .into_iter()
            .rev()
            .collect();
            if ms.is_empty() {
                continue;
            }
            if total == 0 {
                self.begin_change(true);
            }
            let b = &mut self.doc.blocks[bi];
            for (lo, hi) in ms {
                let f = b.styles.get(lo).copied().unwrap_or_default();
                b.replace_range(lo, hi, &rep, f);
                total += 1;
            }
        }
        if total > 0 {
            self.focus_req = None;
            self.status = format!("{} {}", total, t(self.lang, "replacements"));
        } else {
            self.status = t(self.lang, "no_matches").to_string();
        }
        total
    }
}

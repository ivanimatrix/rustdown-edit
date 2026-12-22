//! Operaciones de edición: acciones sobre bloques, tablas y su aplicación centralizada.

use super::*;
use crate::highlight;
use crate::i18n::{t, Lang};
use crate::icons;
use crate::model::*;
use egui::Ui;

#[derive(Clone, Copy)]
pub(super) enum TableOp {
    RowAbove(usize),
    RowBelow(usize),
    DupRow(usize),
    DelRow(usize),
    ColLeft(usize),
    ColRight(usize),
    DelCol(usize),
    MoveRow(usize, i32),
    MoveCol(usize, i32),
    SetAlign(usize, crate::model::Align),
    Sort(usize, bool),
    ClearCell(usize, usize),
    DelTable,
    /// Tab en la última celda: añade una fila y salta a ella.
    AppendRow,
    /// Enter en una celda: baja a la celda de abajo (o crea una fila).
    EnterDown(usize, usize),
}

fn table_icon(key: &str) -> &'static str {
    match key {
        "tbl_row_above" => icons::ROW_ABOVE,
        "tbl_row_below" => icons::ROW_BELOW,
        "tbl_dup_row" => icons::ROW_DUP,
        "tbl_move_up" => icons::MOVE_UP,
        "tbl_move_down" => icons::MOVE_DOWN,
        "tbl_del_row" => icons::DELETE_ROW,
        "tbl_col_left" => icons::COL_LEFT,
        "tbl_col_right" => icons::COL_RIGHT,
        "tbl_move_left" => icons::MOVE_LEFT,
        "tbl_move_right" => icons::MOVE_RIGHT,
        "tbl_del_col" => icons::DELETE_COL,
        "tbl_sort_asc" => icons::SORT_ASC,
        "tbl_sort_desc" => icons::SORT_DESC,
        "tbl_clear_cell" => icons::CLEAR_CELL,
        "tbl_del_table" => icons::DELETE_TABLE,
        _ => icons::TABLE,
    }
}

pub(super) fn table_item(
    ui: &mut Ui,
    l: Lang,
    enabled: bool,
    key: &'static str,
    op: TableOp,
    ops: &mut Vec<TableOp>,
) {
    if ui
        .add_enabled(
            enabled,
            egui::Button::new(icons::with_label(table_icon(key), t(l, key))),
        )
        .clicked()
    {
        ops.push(op);
        ui.close_menu();
    }
}

/// Menú de operaciones de tabla (se usa en el menú contextual de la celda y en el menú «Tabla»).
pub(super) fn table_menu(
    ui: &mut Ui,
    l: Lang,
    r: usize,
    c: usize,
    nrows: usize,
    ncols: usize,
    cur: crate::model::Align,
    ops: &mut Vec<TableOp>,
) {
    use crate::model::Align as A;
    table_item(ui, l, r > 0, "tbl_row_above", TableOp::RowAbove(r), ops);
    table_item(ui, l, true, "tbl_row_below", TableOp::RowBelow(r), ops);
    table_item(ui, l, true, "tbl_dup_row", TableOp::DupRow(r), ops);
    table_item(ui, l, r > 1, "tbl_move_up", TableOp::MoveRow(r, -1), ops);
    table_item(
        ui,
        l,
        r > 0 && r + 1 < nrows,
        "tbl_move_down",
        TableOp::MoveRow(r, 1),
        ops,
    );
    table_item(ui, l, nrows > 1, "tbl_del_row", TableOp::DelRow(r), ops);
    ui.separator();
    table_item(ui, l, true, "tbl_col_left", TableOp::ColLeft(c), ops);
    table_item(ui, l, true, "tbl_col_right", TableOp::ColRight(c), ops);
    table_item(ui, l, c > 0, "tbl_move_left", TableOp::MoveCol(c, -1), ops);
    table_item(
        ui,
        l,
        c + 1 < ncols,
        "tbl_move_right",
        TableOp::MoveCol(c, 1),
        ops,
    );
    table_item(ui, l, ncols > 1, "tbl_del_col", TableOp::DelCol(c), ops);
    ui.separator();
    for (a, icon, key) in [
        (A::Left, icons::ALIGN_LEFT, "tbl_align_left"),
        (A::Center, icons::ALIGN_CENTER, "tbl_align_center"),
        (A::Right, icons::ALIGN_RIGHT, "tbl_align_right"),
    ] {
        let mark = if cur == a {
            icons::CHECK_SQUARE
        } else {
            icons::SQUARE
        };
        let label = format!("{mark} {icon} {}", t(l, key));
        if ui.button(label).clicked() {
            ops.push(TableOp::SetAlign(c, a));
            ui.close_menu();
        }
    }
    ui.separator();
    table_item(
        ui,
        l,
        nrows > 2,
        "tbl_sort_asc",
        TableOp::Sort(c, true),
        ops,
    );
    table_item(
        ui,
        l,
        nrows > 2,
        "tbl_sort_desc",
        TableOp::Sort(c, false),
        ops,
    );
    ui.separator();
    table_item(ui, l, true, "tbl_clear_cell", TableOp::ClearCell(r, c), ops);
    table_item(ui, l, true, "tbl_del_table", TableOp::DelTable, ops);
}

pub(super) enum BlockAct {
    ToggleTask(usize),
    Table(u64, TableOp),
    Enter { idx: usize, a: usize, b: usize },
    ExitCode(usize),
    BackStart(usize),
    Indent(usize, i32),
    Focus { idx: usize, end: bool },
    DelRule(usize),
    ImageScale(usize, u8),
    SetLang(usize, String),
    SetTableCaption(usize, String),
}

impl App {
    pub(super) fn active_cell_info(
        &self,
    ) -> Option<(u64, usize, usize, usize, usize, crate::model::Align)> {
        let (u, r, c) = self.active_cell?;
        let tb = self
            .doc
            .blocks
            .iter()
            .find(|b| b.uid == u)?
            .table
            .as_ref()?;
        if r >= tb.rows.len() || c >= tb.cols() {
            return None;
        }
        Some((
            u,
            r,
            c,
            tb.rows.len(),
            tb.cols(),
            tb.aligns.get(c).copied().unwrap_or_default(),
        ))
    }

    pub(super) fn apply_table_op(&mut self, uid: u64, op: TableOp) {
        let Some(i) = self.doc.blocks.iter().position(|b| b.uid == uid) else {
            return;
        };
        if self.doc.blocks[i].table.is_none() {
            return;
        }
        self.begin_change(true);
        if matches!(op, TableOp::DelTable) {
            self.doc.blocks.remove(i);
            if self.doc.blocks.is_empty() {
                self.doc.blocks.push(Block::new(Kind::Para));
            }
            self.active_cell = None;
            return;
        }
        let tb = self.doc.blocks[i].table.as_mut().unwrap();
        tb.normalize();
        let mut focus: Option<(usize, usize)> = None;
        match op {
            TableOp::RowAbove(r) => {
                if r > 0 {
                    tb.insert_row(r);
                    focus = Some((r, 0));
                }
            }
            TableOp::RowBelow(r) => {
                tb.insert_row(r + 1);
                focus = Some((r + 1, 0));
            }
            TableOp::DupRow(r) => {
                tb.dup_row(r);
                focus = Some((r + 1, 0));
            }
            TableOp::DelRow(r) => {
                if tb.delete_row(r) {
                    focus = Some((r.min(tb.rows.len() - 1), 0));
                }
            }
            TableOp::ColLeft(c) => {
                let al = tb.aligns.get(c).copied().unwrap_or_default();
                tb.insert_col(c, al);
                focus = Some((0, c));
            }
            TableOp::ColRight(c) => {
                let al = tb.aligns.get(c).copied().unwrap_or_default();
                tb.insert_col(c + 1, al);
                focus = Some((0, c + 1));
            }
            TableOp::DelCol(c) => {
                if tb.delete_col(c) {
                    focus = Some((0, c.min(tb.cols() - 1)));
                }
            }
            TableOp::MoveRow(r, d) => {
                if tb.move_row(r, d) {
                    focus = Some(((r as i32 + d) as usize, 0));
                }
            }
            TableOp::MoveCol(c, d) => {
                if tb.move_col(c, d) {
                    focus = Some((0, (c as i32 + d) as usize));
                }
            }
            TableOp::SetAlign(c, a) => {
                if c < tb.aligns.len() {
                    tb.aligns[c] = a;
                }
            }
            TableOp::Sort(c, asc) => tb.sort_by_col(c, asc),
            TableOp::ClearCell(r, c) => {
                if let Some(cell) = tb.rows.get_mut(r).and_then(|row| row.get_mut(c)) {
                    *cell = Block::new(Kind::Para);
                    focus = Some((r, c));
                }
            }
            TableOp::AppendRow => {
                let last = tb.rows.len();
                tb.insert_row(last);
                focus = Some((last, 0));
            }
            TableOp::EnterDown(r, c) => {
                if r + 1 >= tb.rows.len() {
                    let last = tb.rows.len();
                    tb.insert_row(last);
                }
                focus = Some((r + 1, c));
            }
            TableOp::DelTable => {}
        }
        if let Some((r, c)) = focus {
            if let Some(cell) = tb.rows.get(r).and_then(|row| row.get(c)) {
                self.focus_cell = Some(cell.uid);
                self.active_cell = Some((uid, r, c));
            }
        }
    }

    pub(super) fn apply_block_actions(&mut self, acts: Vec<BlockAct>) {
        if !acts.is_empty() {
            self.doc_sel = None;
        }
        for a in acts {
            match a {
                BlockAct::Enter { idx, a, b } => {
                    if idx >= self.doc.blocks.len() {
                        continue;
                    }
                    self.begin_change(true);
                    let (lo, hi) = (a.min(b), a.max(b));
                    let kind = self.doc.blocks[idx].kind;
                    delete_range(&mut self.doc.blocks[idx], lo, hi);
                    let blk = &mut self.doc.blocks[idx];
                    if kind == Kind::Para && lo >= blk.styles.len() {
                        let t = blk.text.trim().to_string();
                        if let Some(rest) = t.strip_prefix("```") {
                            if !rest.contains('`') {
                                let name = rest.trim();
                                blk.kind = Kind::Code;
                                blk.lang = highlight::find(name)
                                    .map(|s| s.name.to_string())
                                    .unwrap_or_else(|| name.to_string());
                                blk.text.clear();
                                blk.shadow.clear();
                                blk.styles.clear();
                                let (u, lg) = (blk.uid, blk.lang.clone());
                                self.last_code_lang = lg;
                                self.focus_uid(u, 0, 0);
                                continue;
                            }
                        }
                    }
                    let blk = &mut self.doc.blocks[idx];
                    if blk.text.is_empty() && (kind.is_list() || kind == Kind::Quote) {
                        if kind.is_list() && blk.level > 0 {
                            blk.level -= 1;
                        } else {
                            blk.kind = Kind::Para;
                            blk.level = 0;
                        }
                        let u = blk.uid;
                        self.focus_uid(u, 0, 0);
                        continue;
                    }
                    let at_end = lo >= blk.styles.len();
                    let last_fmt = if lo > 0 {
                        blk.styles.get(lo - 1).copied()
                    } else {
                        None
                    };
                    let mut tail = blk.split_at(lo);
                    if matches!(kind, Kind::Heading(_)) && at_end {
                        tail.kind = Kind::Para;
                    }
                    let uid = tail.uid;
                    if tail.text.is_empty() {
                        if let Some(mut f) = last_fmt {
                            f.link = 0;
                            self.pending = Some((uid, f));
                        }
                    }
                    self.doc.blocks.insert(idx + 1, tail);
                    self.focus_uid(uid, 0, 0);
                }
                BlockAct::ExitCode(idx) => {
                    if idx >= self.doc.blocks.len() {
                        continue;
                    }
                    self.begin_change(true);
                    let zone = self.doc.blocks[idx].zone;
                    let mut nb = Block::new(Kind::Para);
                    nb.zone = zone;
                    let uid = nb.uid;
                    self.doc.blocks.insert(idx + 1, nb);
                    self.focus_uid(uid, 0, 0);
                }
                BlockAct::BackStart(idx) => {
                    if idx >= self.doc.blocks.len() {
                        continue;
                    }
                    self.begin_change(true);
                    let kind = self.doc.blocks[idx].kind;
                    if kind != Kind::Para {
                        let blk = &mut self.doc.blocks[idx];
                        if kind.is_list() && blk.level > 0 {
                            blk.level -= 1;
                        } else {
                            blk.kind = Kind::Para;
                            blk.level = 0;
                        }
                        let u = blk.uid;
                        self.focus_uid(u, 0, 0);
                    } else if idx > 0
                        && self.doc.blocks[idx - 1].zone == self.doc.blocks[idx].zone
                    {
                        if self.doc.blocks[idx - 1].kind == Kind::Table {
                            // no se borra una tabla con Retroceso
                        } else if matches!(self.doc.blocks[idx - 1].kind, Kind::Rule | Kind::Image)
                        {
                            self.doc.blocks.remove(idx - 1);
                            let u = self.doc.blocks[idx - 1].uid;
                            self.focus_uid(u, 0, 0);
                        } else {
                            let cur = self.doc.blocks.remove(idx);
                            let prev = &mut self.doc.blocks[idx - 1];
                            let pos = prev.styles.len();
                            prev.append(&cur);
                            let u = prev.uid;
                            self.focus_uid(u, pos, pos);
                        }
                    }
                }
                BlockAct::Indent(idx, d) => {
                    if idx >= self.doc.blocks.len() {
                        continue;
                    }
                    self.begin_change(true);
                    let max = if idx > 0 && self.doc.blocks[idx - 1].kind.is_list() {
                        self.doc.blocks[idx - 1].level + 1
                    } else {
                        0
                    };
                    let b = &mut self.doc.blocks[idx];
                    if b.kind.is_list() {
                        b.level = (b.level as i32 + d).clamp(0, max as i32) as u8;
                    }
                    let (u, s) = (b.uid, self.sel);
                    self.focus_uid(u, s.0, s.1);
                }
                BlockAct::Focus { idx, end } => {
                    let mut j = idx as i32;
                    let step = if end { -1 } else { 1 };
                    while j >= 0
                        && (j as usize) < self.doc.blocks.len()
                        && matches!(
                            self.doc.blocks[j as usize].kind,
                            Kind::Rule | Kind::Image | Kind::Table
                        )
                    {
                        j += step;
                    }
                    if j >= 0 && (j as usize) < self.doc.blocks.len() {
                        let b = &self.doc.blocks[j as usize];
                        let p = if end { b.styles.len() } else { 0 };
                        self.focus_uid(b.uid, p, p);
                    }
                }
                BlockAct::Table(uid, op) => self.apply_table_op(uid, op),
                BlockAct::SetLang(idx, name) => {
                    if idx < self.doc.blocks.len() {
                        self.begin_change(true);
                        self.doc.blocks[idx].lang = name.clone();
                        self.last_code_lang = name;
                    }
                }
                BlockAct::ToggleTask(idx) => {
                    if let Some(checked) = self.doc.blocks.get(idx).and_then(|b| b.task) {
                        self.begin_change(true);
                        self.doc.blocks[idx].task = Some(!checked);
                    }
                }
                BlockAct::ImageScale(idx, pct) => {
                    if idx < self.doc.blocks.len() {
                        self.begin_change(true);
                        if let Some(im) = self.doc.blocks[idx].image.as_mut() {
                            im.scale = pct;
                        }
                    }
                }
                BlockAct::SetTableCaption(idx, cap) => {
                    if idx < self.doc.blocks.len() {
                        self.begin_change(true);
                        if let Some(tb) = self.doc.blocks[idx].table.as_mut() {
                            tb.caption = cap;
                        }
                    }
                }
                BlockAct::DelRule(idx) => {
                    if idx < self.doc.blocks.len() {
                        self.begin_change(true);
                        self.doc.blocks.remove(idx);
                        if self.doc.blocks.is_empty() {
                            self.doc.blocks.push(Block::new(Kind::Para));
                        }
                    }
                }
            }
        }
    }
}

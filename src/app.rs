//! Interfaz de usuario (egui): editor WYSIWYG por bloques, cinta de opciones, paneles y diálogos.

mod chrome;
mod clipboard;
mod dialogs;
mod edit;
mod editor;
mod file;
pub(crate) mod find;
mod outline;
mod panels;
mod ribbon;
mod tools;
mod update_ui;

#[cfg(test)]
pub(crate) use find::FindMatch;

use crate::egui_fonts::FontMgr;
use crate::i18n::Lang;
use crate::markdown;
use crate::model::*;
use crate::model::{Align, Kind, PageSize, Settings, ViewMode};
use edit::{BlockAct, TableOp};
use editor::{build_job, JobCtx};
use egui::{Color32, Key};
use file::{Deferred, ExportKind};
use std::collections::HashMap;
use std::path::PathBuf;

pub use crate::ui::theme::{LayoutPreset, ThemeMode as UiTheme, UiDensity};

const WELCOME: &str = "# Bienvenido a <span style=\"color:#1f6feb\">rustdown-edit</span>\n\nEscribe directamente: lo que ves es lo que se exporta. Usa la barra superior para aplicar **negrita**, *cursiva*, <u>subrayado</u>, ~~tachado~~, <span style=\"color:#d1242f\">colores</span>, <span style=\"font-family:'Times New Roman'\">otras fuentes</span> y <span style=\"font-size:18pt\">tamaños</span>.\n\n- Listas con viñetas y numeradas (Tab / Mayús+Tab para anidar)\n- Títulos, citas, bloques de código y enlaces\n- Vista de **página** (A4, Carta…) o **web (HTML)** desde el menú Ver\n\n> Todo se guarda como Markdown estándar. Los colores y fuentes usan HTML en línea, que cualquier visor Markdown entiende.\n\nExporta a PDF, HTML o Word desde Archivo → Exportar.\n";

pub struct App {
    doc: Doc,
    path: Option<PathBuf>,
    dirty: bool,
    fm: FontMgr,
    lang: Lang,
    zoom: f32,
    source_mode: bool,
    source: String,
    /// Bloque con foco (uid) y su selección (ancla, cabeza) en caracteres.
    active: Option<u64>,
    sel: (usize, usize),
    focus_req: Option<(u64, usize, usize)>,
    /// Formato para el próximo texto que se escriba (uid del bloque, formato).
    pending: Option<(u64, Fmt)>,
    caret_fmt: Fmt,
    /// Instantáneas completas del documento (bloques, ajustes de página, fuentes y enlaces).
    undo: Vec<Doc>,
    redo: Vec<Doc>,
    committed: Doc,
    last_push: f64,
    now: f64,
    changed: bool,
    status: String,
    show_page_setup: bool,
    link_dialog: Option<String>,
    confirm: Option<Deferred>,
    allow_close: bool,
    color: [u8; 3],
    content_h: f32,
    last_title: String,
    active_cell: Option<(u64, usize, usize)>,
    last_code_lang: String,
    block_rects: Vec<(u64, egui::Rect)>,
    content_end: f32,
    started: bool,
    sheet_rect: egui::Rect,
    focus_cell: Option<u64>,
    /// Rango de caracteres a seleccionar en la celda enfocada en el próximo fotograma.
    focus_cell_range: Option<(usize, usize)>,
    /// Última selección conocida dentro de la celda activa.
    cell_sel: (usize, usize),
    table_dialog: Option<(usize, usize)>,
    /// Diálogo de edición de imagen (índice del bloque).
    image_edit_dialog: Option<usize>,
    /// Diálogo de edición de leyenda de tabla (uid del bloque).
    table_caption_dialog: Option<u64>,
    /// Diálogo de edición de estilo reutilizable (índice en styles_library).
    edit_style_dialog: Option<usize>,
    images: HashMap<std::path::PathBuf, Option<(egui::TextureHandle, u32, u32)>>,
    /// Formato copiado con el pincel de formato.
    format_clip: Option<Fmt>,
    /// Diálogo de guardado de estilo (nombre temporal).
    save_style_dialog: Option<String>,
    /// Panel de buscar y reemplazar.
    show_find: bool,
    find_query: String,
    replace_query: String,
    find_case: bool,
    find_regex: bool,
    /// Marca de tiempo del último autoguardado correcto.
    last_autosave: f64,
    /// Panel de navegación por encabezados.
    show_outline: bool,
    /// Bloque al que hay que desplazar la vista en el próximo fotograma.
    scroll_to_uid: Option<u64>,
    /// Selección entre bloques (Fase 2); `None` usa la selección nativa del bloque.
    doc_sel: Option<crate::range::DocRange>,
    /// Portapapeles interno enriquecido (texto, Markdown, HTML).
    rich_clip: Option<crate::clip::Clip>,
    /// El cursor del bloque enfocado está en la primera/última fila visual.
    caret_first_row: bool,
    caret_last_row: bool,
    // ───────────── Fase 7: cinta, paneles y personalización ─────────────
    /// Pestaña activa de la cinta de opciones.
    ribbon_tab: ribbon::RibbonTab,
    /// Panel de propiedades (derecha).
    show_props: bool,
    /// Panel de miniaturas de página (derecha, solo vista de página).
    show_thumbs: bool,
    /// Tema claro/oscuro de la interfaz.
    theme: UiTheme,
    /// Densidad de espaciado de la interfaz.
    density: UiDensity,
    /// Distribución general: minimalista, equilibrada o cinta clásica.
    layout: LayoutPreset,
    /// Atajos reasignados por el usuario: nombre de acción → (modificadores, tecla).
    shortcut_overrides: HashMap<&'static str, (egui::Modifiers, egui::Key)>,
    /// Acción esperando captura de tecla en el diálogo de preferencias.
    shortcut_capture: Option<&'static str>,
    /// Diálogo de preferencias (atajos / apariencia).
    show_shortcuts: bool,
    /// Pestaña activa del diálogo de preferencias.
    settings_tab: dialogs::SettingsTab,
    /// Estado de la comprobación de actualizaciones.
    pub(super) update_state: UpdateUi,
    /// Canal de la comprobación en segundo plano.
    pub(super) update_rx:
        Option<std::sync::mpsc::Receiver<Result<crate::update::CheckResult, String>>>,
    /// Diálogo de actualizaciones visible.
    pub(super) show_update_dialog: bool,
    /// La comprobación automática al inicio ya se lanzó.
    update_auto_started: bool,
    #[cfg(test)]
    /// (solo pruebas) rect del campo de tamaño en el panel de propiedades.
    pub(crate) dbg_size_rect: Option<egui::Rect>,
    #[cfg(test)]
    /// (solo pruebas) rect del campo de tamaño en el diálogo de página.
    pub(crate) dbg_dialog_size_rect: Option<egui::Rect>,
    #[cfg(test)]
    /// (solo pruebas) rect del campo de tamaño de fuente de la cinta.
    pub(crate) dbg_ribbon_size_rect: Option<egui::Rect>,
    #[cfg(test)]
    /// (solo pruebas) ítems del desplegable de tamaño de la cinta: (pt, rect).
    pub(crate) dbg_ribbon_size_items: Vec<(u8, egui::Rect)>,
    #[cfg(test)]
    /// (solo pruebas) bandas visuales de cabecera/pie dibujadas: (zona, rect).
    pub(crate) dbg_zone_bands: Vec<(Zone, egui::Rect)>,
}

/// Estado visible de la comprobación de actualizaciones.
#[derive(Clone, Debug)]
pub(super) enum UpdateUi {
    Idle,
    Checking,
    UpToDate(String),
    Available {
        current: String,
        release: crate::update::ReleaseInfo,
    },
    Failed(String),
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::with_ctx(&cc.egui_ctx)
    }

    pub fn with_ctx(ctx: &egui::Context) -> Self {
        let fm = FontMgr::new(ctx);
        let mut doc = markdown::parse(WELCOME);
        let mut path = None;
        let mut recovered = false;
        if let Some(arg) = std::env::args().nth(1) {
            let p = PathBuf::from(&arg);
            if let Some(rec) = crate::autosave::recover_if_newer(&p) {
                doc = markdown::parse(&rec);
                path = Some(p);
                recovered = true;
            } else if let Ok(s) = std::fs::read_to_string(&arg) {
                doc = markdown::parse(&s);
                path = Some(p);
            }
        }
        let committed = doc.clone();
        let mut app = App {
            doc,
            path,
            dirty: false,
            fm,
            lang: Lang::detect(),
            zoom: 1.0,
            source_mode: false,
            source: String::new(),
            active: None,
            sel: (0, 0),
            focus_req: None,
            pending: None,
            caret_fmt: Fmt::default(),
            undo: vec![],
            redo: vec![],
            committed,
            last_push: -10.0,
            now: 0.0,
            changed: false,
            status: String::new(),
            show_page_setup: false,
            link_dialog: None,
            confirm: None,
            allow_close: false,
            color: [200, 30, 30],
            content_h: 0.0,
            last_title: String::new(),
            active_cell: None,
            last_code_lang: String::new(),
            block_rects: vec![],
            content_end: 0.0,
            started: false,
            sheet_rect: egui::Rect::NOTHING,
            focus_cell: None,
            focus_cell_range: None,
            cell_sel: (0, 0),
            table_dialog: None,
            image_edit_dialog: None,
            table_caption_dialog: None,
            edit_style_dialog: None,
            save_style_dialog: None,
            images: HashMap::new(),
            format_clip: None,
            show_find: false,
            find_query: String::new(),
            replace_query: String::new(),
            find_case: false,
            find_regex: false,
            last_autosave: 0.0,
            show_outline: true,
            scroll_to_uid: None,
            doc_sel: None,
            rich_clip: None,
            caret_first_row: true,
            caret_last_row: true,
            ribbon_tab: ribbon::RibbonTab::Home,
            show_props: false,
            show_thumbs: false,
            theme: UiTheme::Dark,
            density: UiDensity::Balanced,
            layout: LayoutPreset::ClassicRibbon,
            shortcut_overrides: HashMap::new(),
            shortcut_capture: None,
            show_shortcuts: false,
            settings_tab: dialogs::SettingsTab::default(),
            update_state: UpdateUi::Idle,
            update_rx: None,
            show_update_dialog: false,
            update_auto_started: false,
            #[cfg(test)]
            dbg_size_rect: None,
            #[cfg(test)]
            dbg_dialog_size_rect: None,
            #[cfg(test)]
            dbg_ribbon_size_rect: None,
            #[cfg(test)]
            dbg_ribbon_size_items: Vec::new(),
            #[cfg(test)]
            dbg_zone_bands: Vec::new(),
        };
        if recovered {
            app.dirty = true;
            app.status = crate::i18n::t(app.lang, "autosave_recovered").to_string();
        }
        app
    }

    // ───────────── estado y deshacer ─────────────

    pub(super) fn active_idx(&self) -> Option<usize> {
        let u = self.active?;
        self.doc.blocks.iter().position(|b| b.uid == u)
    }

    pub(super) fn begin_change(&mut self, structural: bool) {
        if !self.changed {
            if structural || self.now - self.last_push > 0.9 || self.undo.is_empty() {
                self.undo.push(self.committed.clone());
                if self.undo.len() > 100 {
                    self.undo.remove(0);
                }
                self.last_push = self.now;
            }
            self.redo.clear();
        }
        self.changed = true;
        self.dirty = true;
    }
}

fn take_key(ctx: &egui::Context, key: Key, shift: bool, cmd: bool) -> bool {
    ctx.input_mut(|i| {
        let pos = i.events.iter().position(|e| matches!(e, egui::Event::Key { key: k, pressed: true, modifiers, .. } if *k == key && modifiers.shift == shift && modifiers.command == cmd && !modifiers.alt));
        match pos {
            Some(p) => {
                i.events.remove(p);
                true
            }
            None => false,
        }
    })
}

fn byte_of(s: &str, ch: usize) -> usize {
    s.char_indices().nth(ch).map(|(i, _)| i).unwrap_or(s.len())
}

fn delete_range(b: &mut Block, lo: usize, hi: usize) {
    let hi = hi.min(b.styles.len());
    if lo >= hi {
        return;
    }
    let (bl, bh) = (byte_of(&b.text, lo), byte_of(&b.text, hi));
    b.text.replace_range(bl..bh, "");
    b.styles.drain(lo..hi);
    b.shadow = b.text.clone();
}

fn insert_at(b: &mut Block, pos: usize, s: &str, f: Fmt) {
    let pos = pos.min(b.styles.len());
    let byte = byte_of(&b.text, pos);
    b.text.insert_str(byte, s);
    b.shadow = b.text.clone();
    b.styles
        .splice(pos..pos, std::iter::repeat(f).take(s.chars().count()));
}

fn c32(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

impl App {
    fn is_text_block(b: &Block) -> bool {
        !matches!(b.kind, Kind::Rule | Kind::Image | Kind::Table)
    }

    /// Pone el cursor al principio del primer bloque editable.
    fn focus_first(&mut self) {
        if let Some(b) = self.doc.blocks.iter().find(|b| Self::is_text_block(b)) {
            self.focus_req = Some((b.uid, 0, 0));
        }
    }

    /// Clic en una zona de la hoja que no es texto (márgenes, espacio en blanco bajo el contenido):
    /// el cursor va al bloque más cercano, como en un procesador de texto.
    pub(super) fn focus_at(&mut self, pos: egui::Pos2) {
        if self.block_rects.is_empty() && self.doc.blocks.iter().all(|b| !Self::is_text_block(b)) {
            self.begin_change(true);
            let nb = Block::new(Kind::Para);
            let u = nb.uid;
            let at = self.doc.body_insert_index();
            self.doc.blocks.insert(at, nb);
            self.focus_uid(u, 0, 0);
            return;
        }
        if pos.y > self.content_end {
            let last_is_text = self
                .doc
                .blocks
                .last()
                .map(Self::is_text_block)
                .unwrap_or(false);
            if !last_is_text {
                self.begin_change(true);
                let nb = Block::new(Kind::Para);
                let u = nb.uid;
                let at = self.doc.body_insert_index();
                self.doc.blocks.insert(at, nb);
                self.focus_uid(u, 0, 0);
            } else if let Some(b) = self.doc.blocks.last() {
                let (u, n) = (b.uid, b.styles.len());
                self.focus_uid(u, n, n);
            }
            return;
        }
        let mut best: Option<(f32, u64, egui::Rect)> = None;
        for (uid, r) in &self.block_rects {
            let d = if pos.y < r.top() {
                r.top() - pos.y
            } else if pos.y > r.bottom() {
                pos.y - r.bottom()
            } else {
                0.0
            };
            if best.map_or(true, |(bd, _, _)| d < bd) {
                best = Some((d, *uid, *r));
            }
        }
        if let Some((_, uid, r)) = best {
            let n = self
                .doc
                .blocks
                .iter()
                .find(|b| b.uid == uid)
                .map(|b| b.styles.len())
                .unwrap_or(0);
            let p = if pos.x <= r.center().x { 0 } else { n };
            self.focus_uid(uid, p, p);
        }
    }

    /// Inserta un bloque de código (o convierte el párrafo vacío en el que estás).
    pub(super) fn insert_code_block(&mut self) {
        let lang = self.last_code_lang.clone();
        if let Some(i) = self.active_idx() {
            if self.doc.blocks[i].kind == Kind::Para && self.doc.blocks[i].text.is_empty() {
                self.begin_change(true);
                let b = &mut self.doc.blocks[i];
                b.kind = Kind::Code;
                b.lang = lang;
                let u = b.uid;
                self.focus_uid(u, 0, 0);
                return;
            }
        }
        let mut b = Block::new(Kind::Code);
        b.lang = lang;
        let u = b.uid;
        self.insert_after_active(b);
        self.focus_uid(u, 0, 0);
    }

    pub(super) fn insert_after_active(&mut self, mut b: Block) {
        self.begin_change(true);
        // El bloque nuevo hereda la zona del bloque activo (cuerpo, cabecera o pie).
        let zone = self
            .active_idx()
            .map(|i| self.doc.blocks[i].zone)
            .unwrap_or(Zone::Body);
        b.zone = zone;
        let at = self
            .active_idx()
            .map(|i| i + 1)
            .unwrap_or_else(|| self.doc.body_insert_index());
        self.doc.blocks.insert(at, b);
    }

    /// Inserta cabecera (o enfoca la existente). Convierte el texto legado del
    /// front matter en un bloque editable la primera vez.
    pub(super) fn edit_header(&mut self) {
        self.open_zone(Zone::Header);
    }

    /// Inserta pie de página (o enfoca el existente).
    pub(super) fn edit_footer(&mut self) {
        self.open_zone(Zone::Footer);
    }

    fn open_zone(&mut self, zone: Zone) {
        if let Some(b) = self.doc.blocks.iter().find(|b| b.zone == zone) {
            let (u, n) = (b.uid, b.styles.len());
            self.focus_uid(u, n, n);
            return;
        }
        self.begin_change(true);
        let legacy = match zone {
            Zone::Header => std::mem::take(&mut self.doc.settings.header),
            Zone::Footer => std::mem::take(&mut self.doc.settings.footer),
            Zone::Body => String::new(),
        };
        let mut b = if legacy.trim().is_empty() {
            let mut b = Block::new(Kind::Para);
            b.zone = zone;
            b
        } else {
            let mut b = Block::from_text(Kind::Para, &legacy);
            b.zone = zone;
            b
        };
        b.zone = zone;
        let uid = b.uid;
        let n = b.styles.len();
        let at = match zone {
            Zone::Header => 0,
            Zone::Footer => self.doc.blocks.len(),
            Zone::Body => self.doc.body_insert_index(),
        };
        self.doc.blocks.insert(at, b);
        self.focus_uid(uid, n, n);
    }

    /// Elimina todos los bloques de una zona (cabecera o pie) y su texto legado.
    pub(super) fn remove_zone(&mut self, zone: Zone) {
        if zone == Zone::Body {
            return;
        }
        self.begin_change(true);
        let active_zone = self.active_idx().map(|i| self.doc.blocks[i].zone);
        self.doc.blocks.retain(|b| b.zone != zone);
        match zone {
            Zone::Header => self.doc.settings.header.clear(),
            Zone::Footer => self.doc.settings.footer.clear(),
            Zone::Body => {}
        }
        if active_zone == Some(zone) {
            self.active = None;
            self.doc_sel = None;
            self.focus_first();
        }
        if !self.doc.blocks.iter().any(|b| b.zone == Zone::Body) {
            let mut b = Block::new(Kind::Para);
            b.zone = Zone::Body;
            self.doc.blocks.insert(self.doc.body_insert_index(), b);
        }
    }

    pub(super) fn do_undo(&mut self) {
        if let Some(prev) = self.undo.pop() {
            self.redo.push(self.doc.clone());
            self.doc = prev;
            self.after_history();
        }
    }

    pub(super) fn do_redo(&mut self) {
        if let Some(next) = self.redo.pop() {
            self.undo.push(self.doc.clone());
            self.doc = next;
            self.after_history();
        }
    }

    fn after_history(&mut self) {
        if self.doc.blocks.is_empty() {
            self.doc.blocks.push(Block::new(Kind::Para));
        }
        self.committed = self.doc.clone();
        self.dirty = true;
        self.changed = false;
        self.pending = None;
        self.active = None;
        self.doc_sel = None;
    }

    pub(super) fn compute_caret_fmt(&self) -> Fmt {
        let Some(i) = self.active_idx() else {
            return Fmt::default();
        };
        let b = &self.doc.blocks[i];
        let (lo, hi) = (self.sel.0.min(self.sel.1), self.sel.0.max(self.sel.1));
        let k = if lo == hi { lo.saturating_sub(1) } else { lo };
        b.styles.get(k).copied().unwrap_or_default()
    }

    pub(super) fn current_fmt(&self) -> Fmt {
        match self.pending {
            Some((u, f)) if Some(u) == self.active => f,
            _ => self.caret_fmt,
        }
    }

    pub(super) fn apply_fmt(&mut self, f: &dyn Fn(&mut Fmt)) {
        if let Some(range) = self.doc_sel {
            if !range.collapsed() {
                if let Some(((i0, lo), (i1, hi))) = self.doc.range_parts(range.anchor, range.head) {
                    self.begin_change(true);
                    for i in i0..=i1 {
                        let b = &mut self.doc.blocks[i];
                        if b.table.is_some() || b.image.is_some() || b.kind == Kind::Rule {
                            continue;
                        }
                        let a = if i == i0 { lo } else { 0 };
                        let z = if i == i1 { hi } else { b.styles.len() };
                        for k in a..z.min(b.styles.len()) {
                            f(&mut b.styles[k]);
                        }
                    }
                    return;
                }
            }
        }
        let Some(i) = self.active_idx() else { return };
        let (lo, hi) = (self.sel.0.min(self.sel.1), self.sel.0.max(self.sel.1));
        if lo == hi {
            let mut cur = self.current_fmt();
            f(&mut cur);
            self.pending = Some((self.doc.blocks[i].uid, cur));
            return;
        }
        self.begin_change(true);
        let b = &mut self.doc.blocks[i];
        for k in lo..hi.min(b.styles.len()) {
            f(&mut b.styles[k]);
        }
    }

    /// Copia el formato efectivo en el cursor/selección (pincel de formato).
    pub(super) fn copy_format(&mut self) {
        self.format_clip = Some(self.current_fmt());
    }

    /// Aplica el formato copiado a la selección o al texto que se escriba después.
    pub(super) fn paste_format(&mut self) {
        if let Some(f) = self.format_clip {
            self.apply_fmt(&move |x| *x = f);
        }
    }

    /// Quita todo el formato directo de la selección (o del texto próximo).
    pub(super) fn clear_format(&mut self) {
        self.apply_fmt(&|x| *x = Fmt::default());
    }

    pub(super) fn toggle(&mut self, get: fn(&Fmt) -> bool, set: fn(&mut Fmt, bool)) {
        if let Some(range) = self.doc_sel {
            if !range.collapsed() {
                if let Some(((i0, lo), (i1, hi))) = self.doc.range_parts(range.anchor, range.head) {
                    let mut all = true;
                    let mut any = false;
                    for i in i0..=i1 {
                        let b = &self.doc.blocks[i];
                        if b.table.is_some() || b.image.is_some() || b.kind == Kind::Rule {
                            continue;
                        }
                        let a = if i == i0 { lo } else { 0 };
                        let z = if i == i1 { hi } else { b.styles.len() };
                        for k in a..z.min(b.styles.len()) {
                            any = true;
                            if !get(&b.styles[k]) {
                                all = false;
                            }
                        }
                    }
                    if any {
                        self.apply_fmt(&move |f| set(f, !all));
                        return;
                    }
                }
            }
        }
        let Some(i) = self.active_idx() else { return };
        let (lo, hi) = (self.sel.0.min(self.sel.1), self.sel.0.max(self.sel.1));
        let all = if lo == hi {
            get(&self.current_fmt())
        } else {
            self.doc.blocks[i].styles[lo..hi.min(self.doc.blocks[i].styles.len())]
                .iter()
                .all(get)
        };
        self.apply_fmt(&move |f| set(f, !all));
    }

    pub(super) fn set_kind(&mut self, k: Kind) {
        let Some(i) = self.active_idx() else { return };
        let lang = self.last_code_lang.clone();
        self.begin_change(true);
        let b = &mut self.doc.blocks[i];
        b.kind = k;
        if !k.is_list() {
            b.level = 0;
        }
        if k == Kind::Code {
            b.styles.iter_mut().for_each(|s| *s = Fmt::default());
            if b.lang.is_empty() {
                b.lang = lang;
            }
        }
    }

    pub(super) fn focus_uid(&mut self, uid: u64, a: usize, b: usize) {
        self.focus_req = Some((uid, a, b));
    }

    pub(super) fn refocus_active(&mut self) {
        if let Some(u) = self.active {
            self.focus_req = Some((u, self.sel.0, self.sel.1));
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.frame(ctx);
    }
}

impl App {
    /// Aplica tema y densidad de la interfaz cada fotograma (Fase 7).
    /// Son preferencias de la app: no forman parte del documento ni de su Markdown.
    pub(super) fn apply_ui_style(&mut self, ctx: &egui::Context) {
        crate::ui::theme::apply_theme(ctx, self.theme, self.density);
    }

    pub fn frame(&mut self, ctx: &egui::Context) {
        if !self.started {
            self.started = true;
            self.focus_first();
        }
        self.apply_ui_style(ctx);
        self.fm.begin_frame();
        self.now = ctx.input(|i| i.time);
        self.update_tick(ctx);
        if ctx.input(|i| i.viewport().close_requested()) && self.dirty && !self.allow_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.confirm = Some(Deferred::Quit);
        }
        self.shortcuts(ctx);
        self.clipboard_events(ctx);
        self.top_bar(ctx);
        self.ribbon(ctx);
        self.status_bar(ctx);
        if !self.source_mode {
            self.outline_panel(ctx);
            self.thumbnails_panel(ctx);
            self.properties_panel(ctx);
        }
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(crate::ui::theme::ThemePalette::for_mode(self.theme).bg_canvas)
                    .inner_margin(0.0),
            )
            .show(ctx, |ui| {
                if self.source_mode {
                    self.source_ui(ui);
                } else {
                    self.editor_ui(ui);
                }
            });
        self.dialogs(ctx);
        self.autosave_tick(ctx);
        let title = format!(
            "{}{} — {}",
            if self.dirty { "● " } else { "" },
            self.title_name(),
            crate::APP_TITLE
        );
        if title != self.last_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.last_title = title;
        }
        if self.changed {
            self.committed = self.doc.clone();
            self.changed = false;
            self.status.clear();
        }
        self.fm.end_frame(ctx);
    }
}

#[cfg(test)]
impl App {
    pub fn dbg_for_test(&self) -> String {
        format!(
            "active={:?} focus_req={:?} uids={:?}",
            self.active,
            self.focus_req,
            self.doc
                .blocks
                .iter()
                .take(3)
                .map(|b| b.uid)
                .collect::<Vec<_>>()
        )
    }

    /// Abre el panel de propiedades (como el botón de la cinta).
    pub fn open_props_for_test(&mut self) {
        self.show_props = true;
    }

    /// Abre el diálogo de configuración de página.
    pub fn open_page_setup_for_test(&mut self) {
        self.show_page_setup = true;
    }

    /// Rect del campo de tamaño en el panel de propiedades (último fotograma).
    pub fn size_rect_for_test(&self) -> Option<egui::Rect> {
        self.dbg_size_rect
    }

    /// Rect del campo de tamaño en el diálogo de página (último fotograma).
    pub fn dialog_size_rect_for_test(&self) -> Option<egui::Rect> {
        self.dbg_dialog_size_rect
    }

    /// Rect del campo de tamaño de fuente de la cinta (último fotograma).
    pub fn ribbon_size_rect_for_test(&self) -> Option<egui::Rect> {
        self.dbg_ribbon_size_rect
    }

    /// Ítems visibles del desplegable de tamaño de la cinta: (pt, rect).
    pub fn ribbon_size_items_for_test(&self) -> &[(u8, egui::Rect)] {
        &self.dbg_ribbon_size_items
    }

    /// Bandas visuales de cabecera/pie dibujadas en el último fotograma.
    pub fn zone_bands_for_test(&self) -> &[(Zone, egui::Rect)] {
        &self.dbg_zone_bands
    }

    /// Formato pendiente del cursor: (uid del bloque, tamaño) si hay alguno.
    pub fn pending_fmt_size_for_test(&self) -> Option<(u64, u8)> {
        self.pending.as_ref().map(|(u, f)| (*u, f.size))
    }
    pub fn load_for_test(&mut self, md: &str) {
        self.load_text(md);
    }

    pub fn focus_cell_for_test(&mut self, bi: usize, r: usize, c: usize) {
        let b = &self.doc.blocks[bi];
        let cell = b.table.as_ref().unwrap().rows[r][c].uid;
        self.focus_cell = Some(cell);
        self.active_cell = Some((b.uid, r, c));
    }

    pub fn table_op_for_test(&mut self, bi: usize, op: &str, a: usize, b: usize) {
        let uid = self.doc.blocks[bi].uid;
        let op = match op {
            "row_above" => TableOp::RowAbove(a),
            "row_below" => TableOp::RowBelow(a),
            "dup_row" => TableOp::DupRow(a),
            "del_row" => TableOp::DelRow(a),
            "col_left" => TableOp::ColLeft(a),
            "col_right" => TableOp::ColRight(a),
            "del_col" => TableOp::DelCol(a),
            "move_row_up" => TableOp::MoveRow(a, -1),
            "move_col_right" => TableOp::MoveCol(a, 1),
            "align_right" => TableOp::SetAlign(a, crate::model::Align::Right),
            "sort_asc" => TableOp::Sort(a, true),
            "sort_desc" => TableOp::Sort(a, false),
            "clear" => TableOp::ClearCell(a, b),
            _ => TableOp::DelTable,
        };
        self.apply_table_op(uid, op);
    }

    pub fn code_colors_for_test(&mut self, lang: &str, text: &str) -> Vec<(String, Color32)> {
        let jc = JobCtx {
            kind: Kind::Code,
            base_pt: 12.0,
            pxpt: 1.0,
            base_font: "",
            mono: "",
            names: &[],
            lang,
            line_spacing: 0,
        };
        let job = build_job(
            text,
            &vec![Fmt::default(); text.chars().count()],
            &jc,
            &mut self.fm,
            500.0,
        );
        job.sections
            .iter()
            .map(|s| (job.text[s.byte_range.clone()].to_string(), s.format.color))
            .collect()
    }

    pub fn set_lang_for_test(&mut self, idx: usize, lang: &str) {
        self.apply_block_actions(vec![BlockAct::SetLang(idx, lang.to_string())]);
    }

    pub fn set_table_caption_for_test(&mut self, idx: usize, cap: &str) {
        self.apply_block_actions(vec![BlockAct::SetTableCaption(idx, cap.to_string())]);
    }

    pub fn insert_code_for_test(&mut self) {
        self.insert_code_block();
    }

    pub fn block_rect_for_test(&self, idx: usize) -> Option<egui::Rect> {
        let uid = self.doc.blocks.get(idx)?.uid;
        self.block_rects
            .iter()
            .find(|(u, _)| *u == uid)
            .map(|(_, r)| *r)
    }

    pub fn sheet_rect_for_test(&self) -> egui::Rect {
        self.sheet_rect
    }

    pub fn rects_for_test(&self) -> String {
        format!("sheet={:?} blocks={:?}", self.sheet_rect, self.block_rects)
    }

    pub fn doc_for_test(&self) -> &Doc {
        &self.doc
    }
    pub fn find_open_for_test(&self) -> bool {
        self.show_find
    }
    pub fn set_find_for_test(&mut self, q: &str, r: &str, case: bool) {
        self.find_query = q.to_string();
        self.replace_query = r.to_string();
        self.find_case = case;
    }
    pub fn set_find_regex_for_test(&mut self, regex: bool) {
        self.find_regex = regex;
    }
    pub fn set_find_case_for_test(&mut self, case: bool) {
        self.find_case = case;
    }
    pub fn find_all_for_test(&self) -> Vec<FindMatch> {
        self.find_all()
    }
    pub fn open_find_for_test(&mut self) {
        self.open_find();
    }
    pub fn find_next_for_test(&mut self, backwards: bool) {
        self.find_next(backwards);
    }
    pub fn active_cell_for_test(&self) -> Option<(u64, usize, usize)> {
        self.active_cell
    }
    pub fn cell_selection_for_test(&self) -> (usize, usize) {
        self.cell_sel
    }
    pub fn layout_backgrounds_for_test(
        &mut self,
        text: &str,
        hl: &[(usize, usize)],
    ) -> Vec<(String, [u8; 4])> {
        let jc = JobCtx {
            kind: Kind::Para,
            base_pt: 12.0,
            pxpt: 1.0,
            base_font: "",
            mono: "",
            names: &[],
            lang: "",
            line_spacing: 0,
        };
        let styles = vec![Fmt::default(); text.chars().count()];
        let job = crate::app::editor::build_job_marked(text, &styles, &jc, &mut self.fm, 500.0, hl);
        job.sections
            .iter()
            .map(|s| {
                (
                    job.text[s.byte_range.clone()].to_string(),
                    s.format.background.to_array(),
                )
            })
            .collect()
    }
    pub fn replace_all_for_test(&mut self) -> usize {
        self.replace_all()
    }
    pub fn replace_current_for_test(&mut self) {
        self.replace_current();
    }
    pub fn selection_for_test(&self) -> (Option<u64>, (usize, usize)) {
        (self.active, self.sel)
    }
    pub fn set_path_for_test(&mut self, p: std::path::PathBuf) {
        self.path = Some(p);
    }
    pub fn dirty_for_test(&self) -> bool {
        self.dirty
    }
    pub fn autosave_tick_for_test(&mut self, now: f64) {
        self.now = now;
        self.autosave_tick_for_fake();
    }
    pub fn save_for_test(&mut self) -> bool {
        self.save(false)
    }
    pub fn headings_for_test(&self) -> Vec<(u64, u8, String)> {
        self.headings()
    }
    pub fn jump_to_heading_for_test(&mut self, idx: usize) {
        let hs = self.headings();
        if let Some((uid, _, _)) = hs.get(idx) {
            self.jump_to_uid(*uid);
        }
    }
    pub fn outline_visible_for_test(&self) -> bool {
        self.show_outline
    }
    pub fn insert_toc_for_test(&mut self) {
        self.insert_toc();
    }
    pub fn edit_header_for_test(&mut self) {
        self.edit_header();
    }
    pub fn edit_footer_for_test(&mut self) {
        self.edit_footer();
    }
    pub fn remove_zone_for_test(&mut self, zone: Zone) {
        self.remove_zone(zone);
    }
    pub fn requested_zone_for_test(&self) -> Option<Zone> {
        let (uid, _, _) = self.focus_req?;
        self.doc
            .blocks
            .iter()
            .find(|b| b.uid == uid)
            .map(|b| b.zone)
    }
    pub fn heading_uid_by_anchor_for_test(&self, anchor: &str) -> Option<u64> {
        self.heading_uid_by_anchor(anchor)
    }
    pub fn set_mode_for_test(&mut self, mode: crate::model::ViewMode) {
        self.begin_change(false);
        self.doc.settings.mode = mode;
    }
    pub fn undo_for_test(&mut self) {
        self.do_undo();
    }
    pub fn redo_for_test(&mut self) {
        self.do_redo();
    }
    pub fn focus_for_test(&mut self, idx: usize, a: usize, b: usize) {
        let u = self.doc.blocks[idx].uid;
        self.focus_req = Some((u, a, b));
    }
    pub fn select_for_test(&mut self, idx: usize, a: usize, b: usize) {
        let u = self.doc.blocks[idx].uid;
        self.focus_req = Some((u, a, b));
    }
    pub fn doc_sel_for_test(&self) -> Option<crate::range::DocRange> {
        self.doc_sel
    }
    pub fn rich_clip_for_test(&self) -> Option<&crate::clip::Clip> {
        self.rich_clip.as_ref()
    }
    pub fn set_ui_lang_for_test(&mut self, lang: crate::i18n::Lang) {
        self.lang = lang;
    }
    pub fn set_active_for_test(&mut self, idx: usize) {
        let uid = self.doc.blocks[idx].uid;
        self.active = Some(uid);
        self.doc_sel = None;
        self.sel = (0, 0);
    }
    pub fn align_for_test(&mut self, which: &str) {
        let a = match which {
            "center" => Align::Center,
            "right" => Align::Right,
            _ => Align::Left,
        };
        self.align_selection(a);
    }
    pub fn line_spacing_for_test(&mut self, v: u8) {
        self.set_line_spacing_selection(v);
    }
    pub fn space_after_for_test(&mut self, v: u8) {
        self.set_space_after_selection(v);
    }
    pub fn indent_for_test(&mut self, d: i32) {
        self.indent_selection(d);
    }
    pub fn template_for_test(&mut self, key: &str) -> bool {
        match tools::Template::from_key(key) {
            Some(tp) => self.insert_template(tp),
            None => false,
        }
    }
    pub fn paste_html_for_test(&mut self, text: &str, html: &str) -> bool {
        self.paste_content(text.to_string(), Some(html.to_string()), false)
    }

    /// Guardar el estilo actual (bold, italic, etc.) como estilo nombrado en la biblioteca
    pub fn save_named_style_for_test(&mut self, name: &str) {
        self.save_style_dialog = Some(name.to_string());
        // Simular guardado inmediato para test
        if !name.is_empty() {
            let cur = self.current_fmt();
            self.begin_change(false);
            self.doc.styles_library.push(NamedStyle {
                name: name.to_string(),
                fmt: cur,
            });
            self.save_style_dialog = None;
        }
    }

    /// Aplicar un formato guardado a la selección actual
    pub fn apply_named_style_for_test(&mut self, idx: usize) {
        if let Some(ns) = self.doc.styles_library.get(idx).cloned() {
            self.apply_fmt(&move |f| *f = ns.fmt);
        }
    }

    /// Editar un estilo guardado por índice
    pub fn edit_named_style_for_test(&mut self, idx: usize) {
        if idx < self.doc.styles_library.len() {
            self.edit_style_dialog = Some(idx);
        }
    }

    pub fn open_save_style_dialog_for_test(&mut self) {
        let default_name = format!("Estilo {}", self.doc.styles_library.len() + 1);
        self.save_style_dialog = Some(default_name);
    }

    /// Verificar si el diálogo de edición de estilo está abierto
    pub fn edit_style_dialog_for_test(&self) -> bool {
        self.edit_style_dialog.is_some()
    }

    /// Verificar el diálogo de guardado de estilo
    pub fn save_style_dialog_for_test(&self) -> Option<String> {
        self.save_style_dialog.clone()
    }

    /// Obtener el nombre de un estilo por índice
    pub fn named_style_name_for_test(&self, idx: usize) -> Option<String> {
        self.doc.styles_library.get(idx).map(|ns| ns.name.clone())
    }
}

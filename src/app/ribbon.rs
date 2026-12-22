//! Cinta de opciones (Fase 7): sustituye la barra de menús y la barra de herramientas
//! planas por pestañas contextuales (Archivo, Inicio, Insertar, Diseño, Referencias,
//! Revisar y Vista). Todas las acciones reutilizan los mismos helpers con Undo/Redo.

use super::edit::{table_menu, TableOp};
use super::*;
use crate::highlight;
use crate::i18n::t;
use crate::icons;
use crate::images;
use crate::model::*;
use egui::{Align, Layout, RichText, Ui};

/// Pestañas de la cinta de opciones.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RibbonTab {
    File,
    Home,
    Insert,
    Design,
    References,
    Review,
    View,
}

impl RibbonTab {
    pub const ALL: [RibbonTab; 7] = [
        RibbonTab::File,
        RibbonTab::Home,
        RibbonTab::Insert,
        RibbonTab::Design,
        RibbonTab::References,
        RibbonTab::Review,
        RibbonTab::View,
    ];

    /// Clave i18n de la pestaña.
    pub fn key(self) -> &'static str {
        match self {
            RibbonTab::File => "file",
            RibbonTab::Home => "tab_home",
            RibbonTab::Insert => "tab_insert",
            RibbonTab::Design => "tab_design",
            RibbonTab::References => "tab_refs",
            RibbonTab::Review => "tab_review",
            RibbonTab::View => "view",
        }
    }

    /// Icono de la pestaña.
    pub fn icon(self) -> &'static str {
        match self {
            RibbonTab::File => icons::TAB_FILE,
            RibbonTab::Home => icons::TAB_HOME,
            RibbonTab::Insert => icons::TAB_INSERT,
            RibbonTab::Design => icons::TAB_DESIGN,
            RibbonTab::References => icons::TAB_REFS,
            RibbonTab::Review => icons::TAB_REVIEW,
            RibbonTab::View => icons::TAB_VIEW,
        }
    }

    pub fn from_key(key: &str) -> Option<RibbonTab> {
        RibbonTab::ALL.into_iter().find(|tb| tb.key() == key)
    }
}

/// Acciones de la pestaña Inicio (formato de caracteres y párrafo).
#[derive(Clone, PartialEq, Debug)]
enum ToolAct {
    Kind(Kind),
    Font(String),
    Size(u8),
    Bold,
    Italic,
    Underline,
    Strike,
    Code,
    Highlight,
    Sup,
    Sub,
    Math,
    CopyFmt,
    PasteFmt,
    ClearFmt,
    Color(Option<[u8; 3]>),
    Link,
    Indent(i32),
    Align(crate::model::Align),
    LineSpacing(u8),
    SpaceAfter(u8),
    ApplyNamedStyle(Fmt),
    EditNamedStyle(usize),
    SaveStyle,
    Undo,
    Redo,
}

/// Acciones de la pestaña Archivo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FileAct {
    New,
    Open,
    Save,
    SaveAs,
    Export(ExportKind),
    CheckUpdates,
    Quit,
}

/// Botón grande de cinta (icono + etiqueta; solo icono con tooltip en Balanced).
fn rib_btn(ui: &mut Ui, icon: &str, label: &str, tip: &str) -> bool {
    let compact = ui
        .data(|d| d.get_temp::<bool>(egui::Id::new("ribbon_compact_tools")))
        .unwrap_or(false);
    if compact {
        ui.add(
            egui::Button::new(RichText::new(icon).size(13.0))
                .min_size(egui::vec2(26.0, 20.0)),
        )
        .on_hover_text(label)
        .clicked()
    } else {
        ui.button(RichText::new(format!("{icon} {label}")).size(13.0))
            .on_hover_text(tip)
            .clicked()
    }
}

/// Botón de icono para la barra minimalista.
fn mini_btn(ui: &mut Ui, icon: &str, tip: &str) -> bool {
    ui.add(
        egui::Button::new(RichText::new(icon).size(13.0)).min_size(egui::vec2(24.0, 20.0)),
    )
    .on_hover_text(tip)
    .clicked()
}

/// Tamaños de fuente (pt) de la lista desplegable de la cinta: la escala típica
/// de los procesadores de texto, dentro de un rango legible en página.
const FONT_SIZES: [u8; 22] = [
    6, 7, 8, 9, 10, 11, 12, 14, 16, 18, 20, 22, 24, 26, 28, 32, 36, 40, 48, 56, 64, 72,
];

pub(super) fn kind_options(l: crate::i18n::Lang) -> Vec<(Kind, String)> {
    vec![
        (
            Kind::Para,
            icons::with_label(icons::PARAGRAPH, t(l, "paragraph")),
        ),
        (
            Kind::Heading(1),
            icons::with_label(icons::HEADING, &format!("{} 1", t(l, "heading"))),
        ),
        (
            Kind::Heading(2),
            icons::with_label(icons::HEADING, &format!("{} 2", t(l, "heading"))),
        ),
        (
            Kind::Heading(3),
            icons::with_label(icons::HEADING, &format!("{} 3", t(l, "heading"))),
        ),
        (
            Kind::Heading(4),
            icons::with_label(icons::HEADING, &format!("{} 4", t(l, "heading"))),
        ),
        (
            Kind::Heading(5),
            icons::with_label(icons::HEADING, &format!("{} 5", t(l, "heading"))),
        ),
        (
            Kind::Heading(6),
            icons::with_label(icons::HEADING, &format!("{} 6", t(l, "heading"))),
        ),
        (Kind::Quote, icons::with_label(icons::QUOTE, t(l, "quote"))),
        (
            Kind::Bullet,
            icons::with_label(icons::BULLET, t(l, "bullet")),
        ),
        (
            Kind::Ordered,
            icons::with_label(icons::NUMBERED, t(l, "numbered")),
        ),
        (
            Kind::Code,
            icons::with_label(icons::CODE_BLOCK, t(l, "code")),
        ),
    ]
}

impl App {
    /// Barra de herramientas según la distribución elegida.
    pub(super) fn ribbon(&mut self, ctx: &egui::Context) {
        match self.layout {
            LayoutPreset::Minimal => self.ribbon_minimal(ctx),
            LayoutPreset::Balanced | LayoutPreset::ClassicRibbon => self.ribbon_tabs(ctx),
        }
    }

    /// Barra minimalista: una sola fila delgada de iconos clave.
    fn ribbon_minimal(&mut self, ctx: &egui::Context) {
        let l = self.lang;
        let mut used = false;
        egui::TopBottomPanel::top("ribbon_minimal")
            .exact_height(30.0)
            .frame(
                egui::Frame::new()
                    .fill(ctx.style().visuals.panel_fill)
                    .inner_margin(egui::Margin::symmetric(8, 2)),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.spacing_mut().button_padding = egui::vec2(5.0, 2.0);
                ui.horizontal_centered(|ui| {
                    if mini_btn(ui, icons::SAVE, t(l, "save")) {
                        self.save(false);
                        used = true;
                    }
                    if mini_btn(ui, icons::UNDO, t(l, "undo")) {
                        self.do_undo();
                        used = true;
                    }
                    if mini_btn(ui, icons::REDO, t(l, "redo")) {
                        self.do_redo();
                        used = true;
                    }
                    if !self.source_mode {
                        ui.separator();
                        if mini_btn(ui, "B", t(l, "bold")) {
                            self.toggle(|f| f.bold, |f, v| f.bold = v);
                            used = true;
                        }
                        if mini_btn(ui, "I", t(l, "italic")) {
                            self.toggle(|f| f.italic, |f, v| f.italic = v);
                            used = true;
                        }
                        if mini_btn(ui, "U", t(l, "underline")) {
                            self.toggle(|f| f.underline, |f, v| f.underline = v);
                            used = true;
                        }
                        if mini_btn(ui, "S", t(l, "strike")) {
                            self.toggle(|f| f.strike, |f, v| f.strike = v);
                            used = true;
                        }
                        if mini_btn(ui, "</>", t(l, "code")) {
                            self.toggle(|f| f.code, |f, v| f.code = v);
                            used = true;
                        }
                        ui.separator();
                        if mini_btn(ui, icons::BULLET, t(l, "bullet")) {
                            self.set_kind(Kind::Bullet);
                            used = true;
                        }
                        if mini_btn(ui, icons::NUMBERED, t(l, "numbered")) {
                            self.set_kind(Kind::Ordered);
                            used = true;
                        }
                        if mini_btn(ui, icons::QUOTE, t(l, "quote")) {
                            self.set_kind(Kind::Quote);
                            used = true;
                        }
                        if mini_btn(ui, icons::LINK, t(l, "link")) {
                            self.link_dialog = Some(String::new());
                            used = true;
                        }
                        ui.separator();
                        if mini_btn(ui, icons::FIND, t(l, "find_replace")) {
                            self.open_find();
                            used = true;
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.menu_button(icons::MORE, |ui| {
                            ui.menu_button(
                                icons::with_label(icons::EXPORT, t(l, "export")),
                                |ui| {
                                    for (icon, label, k) in [
                                        (icons::FILE_PDF, "PDF…", ExportKind::Pdf),
                                        (icons::FILE_HTML, "HTML…", ExportKind::Html),
                                        (icons::FILE_DOCX, "Word (.docx)…", ExportKind::Docx),
                                        (icons::FILE_TXT, "Texto / Text (.txt)…", ExportKind::Txt),
                                        (icons::FILE_MD, "Markdown (.md)…", ExportKind::Md),
                                    ] {
                                        if ui.button(icons::with_label(icon, label)).clicked() {
                                            self.export(k);
                                            ui.close_menu();
                                        }
                                    }
                                },
                            );
                            if ui
                                .button(icons::with_label(icons::PAGE_SETUP, t(l, "page_setup")))
                                .clicked()
                            {
                                self.show_page_setup = true;
                                ui.close_menu();
                            }
                            if ui
                                .button(icons::with_label(icons::UPDATE, t(l, "update_check")))
                                .clicked()
                            {
                                self.show_update_dialog = true;
                                self.start_update_check(ctx);
                                ui.close_menu();
                            }
                            if ui
                                .button(icons::with_label(icons::CODE, t(l, "source")))
                                .clicked()
                            {
                                self.toggle_source();
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui
                                .button(icons::with_label(icons::QUIT, t(l, "quit")))
                                .clicked()
                            {
                                self.request(ctx, Deferred::Quit);
                                ui.close_menu();
                            }
                        });
                    });
                });
            });
        if used {
            self.refocus_active();
        }
    }

    /// Cinta clásica: fila de pestañas + fila de herramientas de la pestaña activa.
    fn ribbon_tabs(&mut self, ctx: &egui::Context) {
        let l = self.lang;
        egui::TopBottomPanel::top("ribbon_tabs").show(ctx, |ui| {
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.add_space(4.0);
                let mut sel = self.ribbon_tab;
                for tb in RibbonTab::ALL {
                    if ui
                        .selectable_label(
                            sel == tb,
                            RichText::new(icons::with_label(tb.icon(), t(l, tb.key())))
                                .size(14.0),
                        )
                        .clicked()
                    {
                        sel = tb;
                    }
                }
                self.ribbon_tab = sel;
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .button(icons::SETTINGS)
                        .on_hover_text(t(l, "settings_btn"))
                        .clicked()
                    {
                        self.show_shortcuts = true;
                    }
                });
            });
            ui.add_space(2.0);
        });
        // En modo fuente solo tienen sentido Archivo y Vista.
        let has_tools =
            !self.source_mode || matches!(self.ribbon_tab, RibbonTab::File | RibbonTab::View);
        if !has_tools {
            return;
        }
        match self.ribbon_tab {
            RibbonTab::File => self.tab_file(ctx),
            RibbonTab::Home => self.tab_home(ctx),
            RibbonTab::Insert => self.tab_insert(ctx),
            RibbonTab::Design => self.tab_design(ctx),
            RibbonTab::References => self.tab_references(ctx),
            RibbonTab::Review => self.tab_review(ctx),
            RibbonTab::View => self.tab_view(ctx),
        }
    }

    fn tools_panel<R>(&mut self, ctx: &egui::Context, add: impl FnOnce(&mut Self, &mut Ui) -> R) {
        let compact = self.layout == LayoutPreset::Balanced;
        egui::TopBottomPanel::top("ribbon_tools").show(ctx, |ui| {
            ui.data_mut(|d| {
                d.insert_temp(egui::Id::new("ribbon_compact_tools"), compact);
            });
            ui.add_space(if compact { 1.0 } else { 2.0 });
            ui.horizontal_wrapped(|ui| {
                add(self, ui);
            });
            ui.add_space(if compact { 1.0 } else { 2.0 });
        });
    }

    // ───────────── Archivo ─────────────

    fn tab_file(&mut self, ctx: &egui::Context) {
        let l = self.lang;
        let mut acts: Vec<FileAct> = vec![];
        self.tools_panel(ctx, |app, ui| {
            if rib_btn(ui, icons::NEW, t(l, "new"), t(l, "new")) {
                acts.push(FileAct::New);
            }
            if rib_btn(ui, icons::OPEN, t(l, "open"), t(l, "open")) {
                acts.push(FileAct::Open);
            }
            if rib_btn(ui, icons::SAVE, t(l, "save"), t(l, "save")) {
                acts.push(FileAct::Save);
            }
            if rib_btn(ui, icons::SAVE_AS, t(l, "save_as"), t(l, "save_as")) {
                acts.push(FileAct::SaveAs);
            }
            ui.menu_button(
                icons::with_label(icons::EXPORT, t(l, "export")),
                |ui| {
                    for (icon, label, k) in [
                        (icons::FILE_PDF, "PDF…", ExportKind::Pdf),
                        (icons::FILE_HTML, "HTML…", ExportKind::Html),
                        (icons::FILE_DOCX, "Word (.docx)…", ExportKind::Docx),
                        (icons::FILE_TXT, "Texto / Text (.txt)…", ExportKind::Txt),
                        (icons::FILE_MD, "Markdown (.md)…", ExportKind::Md),
                    ] {
                        if ui.button(icons::with_label(icon, label)).clicked() {
                            acts.push(FileAct::Export(k));
                            ui.close_menu();
                        }
                    }
                },
            );
            ui.separator();
            if rib_btn(ui, icons::UPDATE, t(l, "update_check"), t(l, "update_check")) {
                acts.push(FileAct::CheckUpdates);
            }
            if rib_btn(ui, icons::QUIT, t(l, "quit"), t(l, "quit")) {
                acts.push(FileAct::Quit);
            }
        });
        for a in acts {
            match a {
                FileAct::New => self.request(ctx, Deferred::New),
                FileAct::Open => self.request(ctx, Deferred::Open),
                FileAct::Save => {
                    self.save(false);
                }
                FileAct::SaveAs => {
                    self.save(true);
                }
                FileAct::Export(k) => self.export(k),
                FileAct::CheckUpdates => {
                    self.show_update_dialog = true;
                    self.start_update_check(ctx);
                }
                FileAct::Quit => self.request(ctx, Deferred::Quit),
            }
        }
    }

    // ───────────── Inicio ─────────────

    fn tab_home(&mut self, ctx: &egui::Context) {
        let l = self.lang;
        let cur = self.current_fmt();
        let ai = self.active_idx();
        let kind = ai.map(|i| self.doc.blocks[i].kind);
        let base_size = ai
            .map(|i| self.doc.base_size(&self.doc.blocks[i]))
            .unwrap_or(self.doc.settings.size);
        let font_label = if cur.font != 0 {
            self.doc.font_name(cur.font).to_string()
        } else if self.doc.settings.font.is_empty() {
            t(l, "default").to_string()
        } else {
            self.doc.settings.font.clone()
        };
        let families = self.fm.sys.families.clone();
        let mut acts: Vec<ToolAct> = vec![];
        let mut size_changed = false;
        let mut col = self.color;
        #[cfg(test)]
        {
            self.dbg_ribbon_size_items.clear();
        }
        self.tools_panel(ctx, |app, ui| {
            let kinds = kind_options(l);
            let kind_label = kinds
                .iter()
                .find(|(k, _)| Some(*k) == kind)
                .map(|(_, s)| s.clone())
                .unwrap_or_else(|| t(l, "paragraph").to_string());
            egui::ComboBox::from_id_salt("kind")
                .selected_text(kind_label)
                .width(110.0)
                .show_ui(ui, |ui| {
                    for (k, label) in &kinds {
                        if ui.selectable_label(Some(*k) == kind, label).clicked() {
                            acts.push(ToolAct::Kind(*k));
                        }
                    }
                });
            egui::ComboBox::from_id_salt("font")
                .selected_text(font_label)
                .width(140.0)
                .show_ui(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(340.0)
                        .show(ui, |ui| {
                            if ui
                                .selectable_label(cur.font == 0, t(l, "default"))
                                .clicked()
                            {
                                acts.push(ToolAct::Font(String::new()));
                            }
                            for fam in &families {
                                if ui.selectable_label(false, fam).clicked() {
                                    acts.push(ToolAct::Font(fam.clone()));
                                }
                            }
                        });
                });
            // Lista desplegable de tamaños estándar (incluye el tamaño actual si
            // no está en la lista, p. ej. un valor fijado a mano).
            let cur_size: u8 = if cur.size != 0 {
                cur.size
            } else {
                base_size.round() as u8
            };
            let mut sizes = FONT_SIZES.to_vec();
            if !sizes.contains(&cur_size) {
                sizes.push(cur_size);
                sizes.sort_unstable();
            }
            let size_combo = egui::ComboBox::from_id_salt("font_size")
                .selected_text(format!("{cur_size} pt"))
                .width(84.0)
                .show_ui(ui, |ui| {
                    for s in sizes {
                        let r = ui.selectable_label(cur_size == s, format!("{s} pt"));
                        #[cfg(test)]
                        {
                            app.dbg_ribbon_size_items.push((s, r.rect));
                        }
                        if r.clicked() {
                            size_changed = true;
                            acts.push(ToolAct::Size(s));
                        }
                    }
                });
            #[cfg(test)]
            {
                app.dbg_ribbon_size_rect = Some(size_combo.response.rect);
            }
            size_combo.response.on_hover_text(t(l, "size"));
            ui.separator();
            let tog = |ui: &mut Ui, on: bool, text: RichText, tip: &str| {
                ui.selectable_label(on, text).on_hover_text(tip).clicked()
            };
            if tog(ui, cur.bold, RichText::new("B").strong(), t(l, "bold")) {
                acts.push(ToolAct::Bold);
            }
            if tog(ui, cur.italic, RichText::new("I").italics(), t(l, "italic")) {
                acts.push(ToolAct::Italic);
            }
            if tog(
                ui,
                cur.underline,
                RichText::new("U").underline(),
                t(l, "underline"),
            ) {
                acts.push(ToolAct::Underline);
            }
            if tog(
                ui,
                cur.strike,
                RichText::new("S").strikethrough(),
                t(l, "strike"),
            ) {
                acts.push(ToolAct::Strike);
            }
            if tog(
                ui,
                cur.code,
                RichText::new("</>").monospace(),
                t(l, "inline_code"),
            ) {
                acts.push(ToolAct::Code);
            }
            ui.separator();
            if ui
                .color_edit_button_srgb(&mut col)
                .on_hover_text(t(l, "color"))
                .changed()
            {
                acts.push(ToolAct::Color(Some(col)));
            }
            if ui
                .button(icons::NO_COLOR)
                .on_hover_text(t(l, "no_color"))
                .clicked()
            {
                acts.push(ToolAct::Color(None));
            }
            if tog(
                ui,
                cur.highlight,
                RichText::new(icons::HIGHLIGHT)
                    .background_color(egui::Color32::from_rgb(255, 241, 150)),
                t(l, "highlight"),
            ) {
                acts.push(ToolAct::Highlight);
            }
            if tog(
                ui,
                cur.sup,
                RichText::new(icons::SUPERSCRIPT),
                t(l, "superscript"),
            ) {
                acts.push(ToolAct::Sup);
            }
            if tog(
                ui,
                cur.sub,
                RichText::new(icons::SUBSCRIPT),
                t(l, "subscript"),
            ) {
                acts.push(ToolAct::Sub);
            }
            if tog(
                ui,
                cur.math,
                RichText::new(icons::MATH).monospace(),
                t(l, "math_inline"),
            ) {
                acts.push(ToolAct::Math);
            }
            ui.separator();
            if ui
                .button(icons::COPY_FORMAT)
                .on_hover_text(t(l, "copy_format"))
                .clicked()
            {
                acts.push(ToolAct::CopyFmt);
            }
            if ui
                .add_enabled(
                    app.format_clip.is_some(),
                    egui::Button::new(icons::PASTE_FORMAT),
                )
                .on_hover_text(t(l, "paste_format"))
                .clicked()
            {
                acts.push(ToolAct::PasteFmt);
            }
            if ui
                .button(icons::CLEAR_FORMAT)
                .on_hover_text(t(l, "clear_format"))
                .clicked()
            {
                acts.push(ToolAct::ClearFmt);
            }
            ui.separator();
            if ui
                .button(icons::INDENT)
                .on_hover_text(t(l, "indent"))
                .clicked()
            {
                acts.push(ToolAct::Indent(1));
            }
            if ui
                .button(icons::OUTDENT)
                .on_hover_text(t(l, "outdent"))
                .clicked()
            {
                acts.push(ToolAct::Indent(-1));
            }
            ui.separator();
            if ui
                .add_enabled(!app.undo.is_empty(), egui::Button::new(icons::UNDO))
                .on_hover_text(t(l, "undo"))
                .clicked()
            {
                acts.push(ToolAct::Undo);
            }
            if ui
                .add_enabled(!app.redo.is_empty(), egui::Button::new(icons::REDO))
                .on_hover_text(t(l, "redo"))
                .clicked()
            {
                acts.push(ToolAct::Redo);
            }
            ui.separator();
            egui::ComboBox::from_id_salt("named_styles")
                .selected_text(icons::with_label(icons::STYLES, "Estilos"))
                .width(110.0)
                .show_ui(ui, |ui| {
                    for (idx, ns) in app.doc.styles_library.iter().enumerate() {
                        ui.horizontal(|ui| {
                            if ui
                                .button(icons::with_label(icons::STYLES, &ns.name))
                                .clicked()
                            {
                                acts.push(ToolAct::ApplyNamedStyle(ns.fmt));
                            }
                            if ui
                                .small_button(icons::STYLE_EDIT)
                                .on_hover_text(t(l, "edit_named_style"))
                                .clicked()
                            {
                                acts.push(ToolAct::EditNamedStyle(idx));
                            }
                        });
                    }
                    ui.separator();
                    if ui
                        .button(icons::with_label(icons::STYLE_SAVE, "Guardar actual"))
                        .clicked()
                    {
                        acts.push(ToolAct::SaveStyle);
                    }
                });
        });
        self.color = col;
        self.run_tools(ctx, acts, size_changed);
    }

    /// Ejecuta las acciones de la pestaña Inicio y devuelve el foco al texto si procede.
    ///
    /// `size_edited` indica que el campo de tamaño de fuente acaba de cambiar: mientras
    /// el usuario sigue escribiendo en él, no hay que robarle el foco para devolvérselo
    /// al documento (el dígito siguiente iría al documento en lugar del campo).
    fn run_tools(&mut self, ctx: &egui::Context, acts: Vec<ToolAct>, size_edited: bool) {
        let mut refocus = !acts.is_empty(); // solo se devuelve el foco al texto si se pulsó algo en la cinta
        if size_edited && ctx.memory(|m| m.focused().is_some()) {
            // El campo de tamaño sigue en edición: los ToolAct ya aplicaron el
            // valor; el foco se devuelve al soltarlo (Enter o clic fuera).
            refocus = false;
        }
        for a in acts {
            match a {
                ToolAct::Kind(k) => self.set_kind(k),
                ToolAct::Font(name) => {
                    let id = self.doc.font_id(&name);
                    self.apply_fmt(&move |f| f.font = id);
                }
                ToolAct::Size(s) => {
                    self.apply_fmt(&move |f| f.size = s);
                }
                ToolAct::Bold => self.toggle(|f| f.bold, |f, v| f.bold = v),
                ToolAct::Italic => self.toggle(|f| f.italic, |f, v| f.italic = v),
                ToolAct::Underline => self.toggle(|f| f.underline, |f, v| f.underline = v),
                ToolAct::Strike => self.toggle(|f| f.strike, |f, v| f.strike = v),
                ToolAct::Code => self.toggle(|f| f.code, |f, v| f.code = v),
                ToolAct::Highlight => self.toggle(|f| f.highlight, |f, v| f.highlight = v),
                ToolAct::Sup => self.toggle(
                    |f| f.sup,
                    |f, v| {
                        f.sup = v;
                        if v {
                            f.sub = false;
                        }
                    },
                ),
                ToolAct::Sub => self.toggle(
                    |f| f.sub,
                    |f, v| {
                        f.sub = v;
                        if v {
                            f.sup = false;
                        }
                    },
                ),
                ToolAct::Math => self.toggle(|f| f.math, |f, v| f.math = v),
                ToolAct::CopyFmt => self.copy_format(),
                ToolAct::PasteFmt => self.paste_format(),
                ToolAct::ClearFmt => self.clear_format(),
                ToolAct::Color(c) => {
                    refocus = false;
                    self.apply_fmt(&move |f| f.color = c);
                }
                ToolAct::Link => {
                    refocus = false;
                    self.link_dialog = Some(String::new());
                }
                ToolAct::Indent(d) => {
                    self.indent_selection(d);
                    refocus = false;
                }
                ToolAct::Align(a) => self.align_selection(a),
                ToolAct::LineSpacing(v) => self.set_line_spacing_selection(v),
                ToolAct::SpaceAfter(v) => self.set_space_after_selection(v),
                ToolAct::ApplyNamedStyle(fmt) => {
                    self.apply_fmt(&move |f| *f = fmt);
                }
                ToolAct::SaveStyle => {
                    refocus = false;
                    let default_name = format!("Estilo {}", self.doc.styles_library.len() + 1);
                    self.save_style_dialog = Some(default_name);
                }
                ToolAct::EditNamedStyle(idx) => {
                    refocus = false;
                    if idx < self.doc.styles_library.len() {
                        self.edit_style_dialog = Some(idx);
                    }
                }
                ToolAct::Undo => self.do_undo(),
                ToolAct::Redo => self.do_redo(),
            }
        }
        if refocus {
            self.refocus_active();
        }
    }

    // ───────────── Insertar ─────────────

    fn tab_insert(&mut self, ctx: &egui::Context) {
        let l = self.lang;
        let mut act: Option<InsAct> = None;
        let mut tpl: Option<super::tools::Template> = None;
        let mut table_dialog = false;
        let cell_info = self.active_cell_info();
        let mut tops: Vec<(u64, TableOp)> = vec![];
        self.tools_panel(ctx, |app, ui| {
            if rib_btn(ui, icons::IMAGE, t(l, "insert_image"), t(l, "insert_image")) {
                act = Some(InsAct::Image);
            }
            if rib_btn(ui, icons::TABLE, t(l, "insert_table"), t(l, "insert_table")) {
                table_dialog = true;
            }
            if rib_btn(ui, icons::CODE_BLOCK, t(l, "insert_code"), t(l, "insert_code")) {
                act = Some(InsAct::CodeBlock);
            }
            if rib_btn(ui, icons::LINK, t(l, "link"), t(l, "link")) {
                act = Some(InsAct::Link);
            }
            if rib_btn(ui, icons::RULE, t(l, "insert_rule"), t(l, "insert_rule")) {
                act = Some(InsAct::Rule);
            }
            if rib_btn(ui, icons::TOC, t(l, "insert_toc"), t(l, "insert_toc")) {
                act = Some(InsAct::Toc);
            }
            if rib_btn(
                ui,
                icons::HEADER,
                t(l, "insert_header"),
                t(l, "header_hint"),
            ) {
                act = Some(InsAct::Header);
            }
            if rib_btn(
                ui,
                icons::FOOTER,
                t(l, "insert_footer"),
                t(l, "header_hint"),
            ) {
                act = Some(InsAct::Footer);
            }
            ui.menu_button(
                icons::with_label(icons::TEMPLATES, t(l, "templates")),
                |ui| {
                    for tp in super::tools::Template::ALL {
                        if ui
                            .button(icons::with_label(tp.icon(), t(l, tp.key())))
                            .clicked()
                        {
                            tpl = Some(tp);
                            ui.close_menu();
                        }
                    }
                },
            );
            ui.menu_button(icons::with_label(icons::TABLE, t(l, "table")), |ui| {
                if let Some((uid, r, c, nr, nc, al)) = cell_info {
                    let mut ops = vec![];
                    table_menu(ui, l, r, c, nr, nc, al, &mut ops);
                    tops.extend(ops.into_iter().map(|o| (uid, o)));
                } else {
                    ui.label(RichText::new(t(l, "tbl_hint")).weak());
                }
            });
        });
        if let Some(tp) = tpl {
            self.insert_template(tp);
        }
        if table_dialog {
            self.table_dialog = Some((3, 3));
        }
        for (u, o) in tops {
            self.apply_table_op(u, o);
        }
        match act {
            Some(InsAct::Image) => self.insert_image_from_disk(),
            Some(InsAct::CodeBlock) => self.insert_code_block(),
            Some(InsAct::Link) => self.link_dialog = Some(String::new()),
            Some(InsAct::Rule) => {
                self.insert_after_active(Block::new(Kind::Rule));
            }
            Some(InsAct::Toc) => self.insert_toc(),
            Some(InsAct::Header) => self.edit_header(),
            Some(InsAct::Footer) => self.edit_footer(),
            None => {}
        }
    }

    /// Inserta una imagen elegida con el diálogo del sistema (reutilizado por la cinta y el panel).
    pub(super) fn insert_image_from_disk(&mut self) {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("Image", &["png", "jpg", "jpeg", "gif", "webp", "bmp"])
            .pick_file()
        {
            let base = self
                .path
                .as_ref()
                .and_then(|x| x.parent())
                .map(|x| x.to_path_buf());
            let mut b = Block::new(Kind::Image);
            b.image = Some(ImageData {
                src: images::to_src(&p, base.as_deref()),
                alt: String::new(),
                caption: String::new(),
                scale: 100,
                width_mm: 0.0,
                height_mm: 0.0,
                align: crate::model::Align::Center,
            });
            self.insert_after_active(b);
        }
    }

    // ───────────── Diseño ─────────────

    fn tab_design(&mut self, ctx: &egui::Context) {
        let l = self.lang;
        let ai = self.active_idx();
        let kind = ai.map(|i| self.doc.blocks[i].kind);
        let code_lang: String = ai
            .map(|i| self.doc.blocks[i].lang.clone())
            .unwrap_or_default();
        let cur_align = ai
            .map(|i| self.doc.blocks[i].align)
            .unwrap_or(crate::model::Align::Left);
        let cur_line = ai.map(|i| self.doc.blocks[i].line_spacing).unwrap_or(0);
        let mut acts: Vec<ToolAct> = vec![];
        let mut open_page_setup = false;
        let mut lang_act: Option<String> = None;
        let lang_names = highlight::language_names().to_vec();
        self.tools_panel(ctx, |app, ui| {
            for (al, icon, key) in [
                (crate::model::Align::Left, icons::ALIGN_LEFT, "align_left"),
                (
                    crate::model::Align::Center,
                    icons::ALIGN_CENTER,
                    "align_center",
                ),
                (crate::model::Align::Right, icons::ALIGN_RIGHT, "align_right"),
            ] {
                if ui
                    .selectable_label(cur_align == al, icon)
                    .on_hover_text(t(l, key))
                    .clicked()
                {
                    acts.push(ToolAct::Align(al));
                }
            }
            let line_label = match cur_line {
                115 => "1.15",
                130 => "1.3",
                150 => "1.5",
                200 => "2.0",
                0 => "1.0",
                _ => "—",
            };
            egui::ComboBox::from_id_salt("line_spacing")
                .selected_text(format!("{} {line_label}", icons::LINE_SPACING))
                .width(78.0)
                .show_ui(ui, |ui| {
                    for (v, label) in [
                        (0u8, "1.0"),
                        (115, "1.15"),
                        (130, "1.3"),
                        (150, "1.5"),
                        (200, "2.0"),
                    ] {
                        if ui.selectable_label(cur_line == v, label).clicked() {
                            acts.push(ToolAct::LineSpacing(v));
                        }
                    }
                });
            let cur_space = ai.map(|i| app.doc.blocks[i].space_after).unwrap_or(0);
            let mut sp = cur_space as u32;
            if ui
                .add(
                    egui::DragValue::new(&mut sp)
                        .range(0..=48)
                        .speed(1.0)
                        .prefix("¶+")
                        .suffix("pt"),
                )
                .on_hover_text(t(l, "space_after"))
                .changed()
            {
                acts.push(ToolAct::SpaceAfter(sp as u8));
            }
            if kind == Some(Kind::Code) {
                let cur_label = if code_lang.is_empty() {
                    t(l, "plain_text").to_string()
                } else {
                    highlight::find(&code_lang)
                        .map(|s| s.name.to_string())
                        .unwrap_or_else(|| code_lang.clone())
                };
                egui::ComboBox::from_id_salt("code_lang_rb")
                    .selected_text(cur_label)
                    .width(120.0)
                    .show_ui(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .max_height(340.0)
                            .show(ui, |ui| {
                                if ui
                                    .selectable_label(code_lang.is_empty(), t(l, "plain_text"))
                                    .clicked()
                                {
                                    lang_act = Some(String::new());
                                }
                                for name in &lang_names {
                                    if ui
                                        .selectable_label(
                                            highlight::find(&code_lang).map(|s| s.name)
                                                == Some(*name),
                                            *name,
                                        )
                                        .clicked()
                                    {
                                        lang_act = Some(name.to_string());
                                    }
                                }
                            });
                    });
            }
            ui.separator();
            if rib_btn(
                ui,
                icons::PAGE_SETUP,
                t(l, "page_setup"),
                t(l, "page_setup"),
            ) {
                open_page_setup = true;
            }
        });
        if open_page_setup {
            self.show_page_setup = true;
        }
        if let Some(name) = lang_act {
            if let Some(i) = self.active_idx() {
                if self.doc.blocks[i].kind == Kind::Code {
                    self.begin_change(true);
                    self.doc.blocks[i].lang = name.clone();
                    self.last_code_lang = name;
                }
            }
        }
        self.run_tools(ctx, acts, false);
    }

    // ───────────── Referencias ─────────────

    fn tab_references(&mut self, ctx: &egui::Context) {
        let l = self.lang;
        let mut toc = false;
        let mut jump: Option<u64> = None;
        let heads = self.headings();
        self.tools_panel(ctx, |_app, ui| {
            if rib_btn(ui, icons::TOC, t(l, "insert_toc"), t(l, "insert_toc")) {
                toc = true;
            }
            if !heads.is_empty() {
                ui.separator();
                egui::ComboBox::from_id_salt("ref_jump")
                    .selected_text(icons::with_label(icons::NAVIGATOR, t(l, "navigator")))
                    .width(180.0)
                    .show_ui(ui, |ui| {
                        for (uid, lvl, txt) in &heads {
                            let label = format!(
                                "{}{}",
                                "  ".repeat((*lvl as usize).saturating_sub(1)),
                                txt
                            );
                            if ui
                                .selectable_label(
                                    false,
                                    icons::with_label(icons::HEADING, &label),
                                )
                                .clicked()
                            {
                                jump = Some(*uid);
                            }
                        }
                    });
            }
        });
        if toc {
            self.insert_toc();
        }
        if let Some(uid) = jump {
            self.jump_to_uid(uid);
        }
    }

    // ───────────── Revisar ─────────────

    fn tab_review(&mut self, ctx: &egui::Context) {
        let l = self.lang;
        let mut find = false;
        let mut clear = false;
        let mut copyfmt = false;
        let mut pastefmt = false;
        let words: usize = self
            .doc
            .blocks
            .iter()
            .map(|b| b.text.split_whitespace().count())
            .sum();
        let chars: usize = self.doc.blocks.iter().map(|b| b.styles.len()).sum();
        self.tools_panel(ctx, |app, ui| {
            if rib_btn(ui, icons::FIND, t(l, "find_replace"), t(l, "find_replace")) {
                find = true;
            }
            ui.separator();
            if ui
                .add_enabled(
                    app.format_clip.is_some(),
                    egui::Button::new(icons::with_label(
                        icons::PASTE_FORMAT,
                        t(l, "paste_format"),
                    )),
                )
                .clicked()
            {
                pastefmt = true;
            }
            if ui
                .button(icons::with_label(icons::COPY_FORMAT, t(l, "copy_format")))
                .clicked()
            {
                copyfmt = true;
            }
            if ui
                .button(icons::with_label(icons::CLEAR_FORMAT, t(l, "clear_format")))
                .clicked()
            {
                clear = true;
            }
            ui.separator();
            ui.label(
                RichText::new(format!(
                    "{} {} · {} {}",
                    t(l, "words_chars"),
                    words,
                    chars,
                    t(l, "chars")
                ))
                .weak(),
            );
        });
        if find {
            self.open_find();
        }
        if copyfmt {
            self.copy_format();
        }
        if pastefmt {
            self.paste_format();
        }
        if clear {
            self.clear_format();
        }
    }

    // ───────────── Vista ─────────────

    fn tab_view(&mut self, ctx: &egui::Context) {
        let l = self.lang;
        let mut mode = self.doc.settings.mode;
        let mut outline = self.show_outline;
        let mut thumbs = self.show_thumbs;
        let mut props = self.show_props;
        let mut theme = self.theme;
        let mut density = self.density;
        let mut src = self.source_mode;
        let mut page_setup = false;
        let mut zoom_act: Option<u8> = None; // 1 = +, 2 = -, 0 = reset
        self.tools_panel(ctx, |app, ui| {
            ui.radio_value(
                &mut mode,
                ViewMode::Page,
                icons::with_label(icons::PAGE, t(l, "mode_page")),
            );
            ui.radio_value(
                &mut mode,
                ViewMode::Web,
                icons::with_label(icons::WEB, t(l, "mode_web")),
            );
            ui.separator();
            if rib_btn(ui, icons::ZOOM_IN, t(l, "zoom_in"), t(l, "zoom_in")) {
                zoom_act = Some(1);
            }
            if ui
                .button(icons::with_label(icons::ZOOM_RESET, "100%"))
                .on_hover_text(t(l, "zoom_reset"))
                .clicked()
            {
                zoom_act = Some(0);
            }
            if rib_btn(ui, icons::ZOOM_OUT, t(l, "zoom_out"), t(l, "zoom_out")) {
                zoom_act = Some(2);
            }
            ui.separator();
            ui.checkbox(&mut outline, t(l, "navigator"));
            ui.checkbox(&mut thumbs, t(l, "thumbnails"));
            ui.checkbox(&mut props, t(l, "properties"));
            ui.separator();
            ui.checkbox(&mut src, t(l, "source"));
            if rib_btn(
                ui,
                icons::PAGE_SETUP,
                t(l, "page_setup"),
                t(l, "page_setup"),
            ) {
                page_setup = true;
            }
            ui.separator();
            ui.label(t(l, "theme"));
            ui.radio_value(
                &mut theme,
                UiTheme::Light,
                icons::with_label(icons::THEME_LIGHT, t(l, "theme_light")),
            );
            ui.radio_value(
                &mut theme,
                UiTheme::Dark,
                icons::with_label(icons::THEME_DARK, t(l, "theme_dark")),
            );
            ui.separator();
            ui.label(t(l, "density"));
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
                    &mut density,
                    d,
                    icons::with_label(super::chrome::density_icon(d), label),
                );
            }
            ui.separator();
            egui::ComboBox::from_id_salt("ui_lang")
                .selected_text(app.lang.name())
                .width(90.0)
                .show_ui(ui, |ui| {
                    for lg in Lang::ALL {
                        ui.selectable_value(&mut app.lang, lg, lg.name());
                    }
                });
        });
        if mode != self.doc.settings.mode {
            self.begin_change(false);
            self.doc.settings.mode = mode;
        }
        if src != self.source_mode {
            self.toggle_source();
        }
        self.show_outline = outline;
        self.show_thumbs = thumbs;
        self.show_props = props;
        self.theme = theme;
        self.density = density;
        if page_setup {
            self.show_page_setup = true;
        }
        match zoom_act {
            Some(1) => self.zoom_step(1.1),
            Some(2) => self.zoom_step(1.0 / 1.1),
            Some(_) => self.zoom = 1.0,
            None => {}
        }
    }

    /// Ajusta el zoom multiplicándolo por `f` (con redondeo a dos decimales para evitar deriva).
    pub(super) fn zoom_step(&mut self, f: f32) {
        self.zoom = ((self.zoom * f * 100.0).round() / 100.0).clamp(0.5, 2.5);
    }
}

/// Acciones de la pestaña Insertar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum InsAct {
    Image,
    CodeBlock,
    Link,
    Rule,
    Toc,
    Header,
    Footer,
}

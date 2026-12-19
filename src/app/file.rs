//! Gestión de archivos: abrir, guardar, exportar, modo fuente y diálogos del sistema.

use super::*;
use crate::i18n::t;
use crate::model::*;
use crate::{export, markdown};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Deferred {
    New,
    Open,
    Quit,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ExportKind {
    Pdf,
    Html,
    Docx,
    Txt,
    Md,
}

// ───────────── archivos ─────────────

impl App {
    pub(super) fn title_name(&self) -> String {
        self.path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| t(self.lang, "untitled").to_string())
    }

    pub(super) fn apply_source(&mut self) {
        if self.source_mode && markdown::serialize(&self.doc) != self.source {
            let nd = markdown::parse(&self.source);
            self.begin_change(true);
            self.doc = nd;
            self.committed = self.doc.clone();
            self.changed = true;
            self.doc_sel = None;
        }
    }

    pub(super) fn toggle_source(&mut self) {
        if self.source_mode {
            self.apply_source();
            self.source_mode = false;
        } else {
            self.source = markdown::serialize(&self.doc);
            self.source_mode = true;
        }
    }

    pub(super) fn load_text(&mut self, s: &str) {
        self.doc = markdown::parse(s);
        self.committed = self.doc.clone();
        self.undo.clear();
        self.redo.clear();
        self.active = None;
        self.pending = None;
        self.dirty = false;
        self.changed = false;
        self.doc_sel = None;
        self.last_autosave = self.now;
        if self.source_mode {
            self.source = markdown::serialize(&self.doc);
        }
        self.focus_first();
    }

    pub(super) fn proceed(&mut self, ctx: &egui::Context, d: Deferred) {
        match d {
            Deferred::New => {
                self.load_text("");
                self.path = None;
            }
            Deferred::Open => {
                if let Some(p) = rfd::FileDialog::new()
                    .add_filter("Markdown", &["md", "markdown", "mdown", "txt"])
                    .pick_file()
                {
                    let rec = crate::autosave::recover_if_newer(&p);
                    let was_recovered = rec.is_some();
                    match rec.map(Ok).unwrap_or_else(|| std::fs::read_to_string(&p)) {
                        Ok(s) => {
                            self.load_text(&s);
                            self.path = Some(p);
                            if was_recovered {
                                self.dirty = true;
                                self.status = t(self.lang, "autosave_recovered").to_string();
                            }
                        }
                        Err(e) => self.status = format!("{}: {e}", t(self.lang, "error")),
                    }
                }
            }
            Deferred::Quit => {
                self.allow_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    pub(super) fn request(&mut self, ctx: &egui::Context, d: Deferred) {
        if self.dirty {
            self.confirm = Some(d);
        } else {
            self.proceed(ctx, d);
        }
    }

    pub(super) fn save(&mut self, save_as: bool) -> bool {
        self.apply_source();
        let path = match (&self.path, save_as) {
            (Some(p), false) => p.clone(),
            _ => match rfd::FileDialog::new()
                .add_filter("Markdown", &["md"])
                .set_file_name(format!("{}.md", self.title_name().trim_end_matches(".md")))
                .save_file()
            {
                Some(p) => p,
                None => return false,
            },
        };
        let old_path = self.path.clone();
        match std::fs::write(&path, markdown::serialize(&self.doc)) {
            Ok(_) => {
                self.status = format!("{}: {}", t(self.lang, "saved"), path.display());
                if let Some(op) = old_path.filter(|op| op != &path) {
                    crate::autosave::clear(&op);
                }
                crate::autosave::clear(&path);
                self.last_autosave = self.now;
                self.path = Some(path);
                self.dirty = false;
                true
            }
            Err(e) => {
                self.status = format!("{}: {e}", t(self.lang, "error"));
                false
            }
        }
    }

    pub(super) fn export(&mut self, kind: ExportKind) {
        self.apply_source();
        let (ext, label) = match kind {
            ExportKind::Pdf => ("pdf", "PDF"),
            ExportKind::Html => ("html", "HTML"),
            ExportKind::Docx => ("docx", "Word"),
            ExportKind::Txt => ("txt", "Text"),
            ExportKind::Md => ("md", "Markdown"),
        };
        let stem = self.title_name();
        let stem = stem
            .rsplit_once('.')
            .map(|(a, _)| a.to_string())
            .unwrap_or(stem);
        let Some(p) = rfd::FileDialog::new()
            .add_filter(label, &[ext])
            .set_file_name(format!("{stem}.{ext}"))
            .save_file()
        else {
            return;
        };
        let r: Result<(), String> = match kind {
            ExportKind::Pdf => export::to_pdf(
                &self.doc,
                &self.fm.sys,
                &p,
                self.path.as_ref().and_then(|x| x.parent()),
            ),
            ExportKind::Html => std::fs::write(
                &p,
                export::to_html(&self.doc, self.path.as_ref().and_then(|p| p.parent())),
            )
            .map_err(|e| e.to_string()),
            ExportKind::Docx => export::to_docx(
                &self.doc,
                Some(&self.fm.sys),
                &p,
                self.path.as_ref().and_then(|x| x.parent()),
            ),
            ExportKind::Txt => {
                std::fs::write(&p, export::to_text(&self.doc)).map_err(|e| e.to_string())
            }
            ExportKind::Md => {
                std::fs::write(&p, markdown::serialize(&self.doc)).map_err(|e| e.to_string())
            }
        };
        self.status = match r {
            Ok(_) => format!("{}: {}", t(self.lang, "exported"), p.display()),
            Err(e) => format!("{}: {e}", t(self.lang, "error")),
        };
    }
}

impl App {
    /// Comprueba si toca autoguardar (cada 5 s con cambios pendientes) y lo escribe.
    pub(super) fn autosave_tick(&mut self, ctx: &egui::Context) {
        if !self.dirty || self.source_mode {
            return;
        }
        let Some(path) = self.path.clone() else {
            return;
        };
        let interval = 5.0;
        let elapsed = self.now - self.last_autosave;
        if elapsed >= interval {
            match crate::autosave::write(&path, &self.doc) {
                Ok(()) => {
                    self.last_autosave = self.now;
                }
                Err(e) => {
                    self.status = format!("Autoguardado: {e}");
                }
            }
        } else {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(
                (interval - elapsed).max(0.1),
            ));
        }
    }

    /// Variante sin contexto para pruebas deterministas del temporizador.
    pub(super) fn autosave_tick_for_fake(&mut self) {
        if !self.dirty || self.source_mode {
            return;
        }
        let Some(path) = self.path.clone() else {
            return;
        };
        if self.now - self.last_autosave >= 5.0 {
            let _ = crate::autosave::write(&path, &self.doc);
            self.last_autosave = self.now;
        }
    }

    /// Marca cambios como descartados y elimina el autoguardado asociado.
    pub(super) fn discard_changes(&mut self) {
        if let Some(p) = &self.path {
            crate::autosave::clear(p);
        }
        self.dirty = false;
    }
}

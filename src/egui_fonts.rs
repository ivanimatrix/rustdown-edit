//! Carga perezosa de fuentes del sistema en egui (con negrita/cursiva reales y
//! fuentes de respaldo para otros alfabetos).

use crate::sysfonts::SysFonts;
use egui::{FontData, FontDefinitions, FontFamily};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Fuente de iconos de la interfaz (Bootstrap Icons, MIT).
pub(crate) const ICON_FONT_NAME: &str = "bootstrap-icons";
pub(crate) const ICON_FONT_DATA: &[u8] = include_bytes!("../assets/fonts/bootstrap-icons.ttf");

/// Registra la fuente de iconos como primera fuente de respaldo de la interfaz
/// (no de las familias con nombre usadas por el documento). Sus glifos están en
/// el área de uso privado, así que no interfieren con el texto normal.
pub(crate) fn install_icon_font(defs: &mut FontDefinitions) {
    defs.font_data.insert(
        ICON_FONT_NAME.to_owned(),
        Arc::new(FontData::from_static(ICON_FONT_DATA)),
    );
    for fam in [FontFamily::Proportional, FontFamily::Monospace] {
        let list = defs.families.entry(fam).or_default();
        if !list.iter().any(|n| n == ICON_FONT_NAME) {
            list.insert(0, ICON_FONT_NAME.to_owned());
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct FaceStat {
    pub bold: bool,
    pub italic: bool,
}

pub struct FontMgr {
    pub sys: SysFonts,
    data: HashMap<String, Arc<FontData>>,
    stat: HashMap<String, FaceStat>,
    missing: HashSet<String>,
    loaded: HashSet<String>,
    applying: Vec<String>,
    pending: Vec<String>,
    fallback_names: Vec<String>,
}

impl FontMgr {
    pub fn key(fam: &str, bold: bool, italic: bool) -> String {
        format!(
            "{}|{}{}",
            fam,
            if bold { "b" } else { "" },
            if italic { "i" } else { "" }
        )
    }

    pub fn new(ctx: &egui::Context) -> Self {
        let sys = SysFonts::load();
        let mut m = FontMgr {
            sys,
            data: HashMap::new(),
            stat: HashMap::new(),
            missing: HashSet::new(),
            loaded: HashSet::new(),
            applying: vec![],
            pending: vec![],
            fallback_names: vec![],
        };
        // Fuentes de respaldo (CJK, árabe, hebreo, devanagari…): se cargan una vez.
        for name in m.sys.fallbacks().into_iter().take(8) {
            if let Some(face) = m.sys.face(&name, false, false) {
                let mut fd = FontData::from_owned(face.data);
                fd.index = face.index;
                m.data.insert(format!("fb:{name}"), Arc::new(fd));
                m.fallback_names.push(format!("fb:{name}"));
            }
        }
        // Precarga de las familias por defecto en las 4 variantes.
        for fam in [m.sys.sans.clone(), m.sys.serif.clone(), m.sys.mono.clone()] {
            for (b, i) in [(false, false), (true, false), (false, true), (true, true)] {
                m.family(&fam, b, i, false);
            }
        }
        m.apply(ctx);
        m.loaded.extend(m.applying.drain(..));
        m
    }

    /// Devuelve la familia egui para (nombre, negrita, cursiva). Si aún no está cargada
    /// devuelve una familia por defecto y la deja en cola para el siguiente fotograma.
    pub fn family(
        &mut self,
        fam: &str,
        bold: bool,
        italic: bool,
        mono: bool,
    ) -> (FontFamily, FaceStat) {
        let fallback = if mono {
            FontFamily::Monospace
        } else {
            FontFamily::Proportional
        };
        if fam.is_empty() {
            return (fallback, FaceStat::default());
        }
        let key = Self::key(fam, bold, italic);
        if self.loaded.contains(&key) {
            return (FontFamily::Name(key.as_str().into()), self.stat[&key]);
        }
        if !self.missing.contains(&key) && !self.stat.contains_key(&key) {
            match self.sys.face(fam, bold, italic) {
                Some(face) => {
                    let mut fd = FontData::from_owned(face.data);
                    fd.index = face.index;
                    self.data.insert(key.clone(), Arc::new(fd));
                    self.stat.insert(
                        key.clone(),
                        FaceStat {
                            bold: face.bold,
                            italic: face.italic,
                        },
                    );
                    self.pending.push(key);
                }
                None => {
                    self.missing.insert(key);
                }
            }
        }
        (fallback, FaceStat::default())
    }

    pub fn begin_frame(&mut self) {
        self.loaded.extend(self.applying.drain(..));
    }

    pub fn end_frame(&mut self, ctx: &egui::Context) {
        if !self.pending.is_empty() {
            self.applying = std::mem::take(&mut self.pending);
            self.apply(ctx);
            ctx.request_repaint();
        }
    }

    fn apply(&mut self, ctx: &egui::Context) {
        let mut defs = FontDefinitions::default();
        let base_prop = defs
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default();
        // La fuente de iconos solo se añade a las familias de la interfaz, no a
        // las familias con nombre usadas por el documento.
        install_icon_font(&mut defs);
        for fb in &self.fallback_names {
            defs.font_data.insert(fb.clone(), self.data[fb].clone());
            for fam in [FontFamily::Proportional, FontFamily::Monospace] {
                defs.families.entry(fam).or_default().push(fb.clone());
            }
        }
        let keys: Vec<String> = self
            .loaded
            .iter()
            .chain(self.applying.iter())
            .cloned()
            .collect();
        for key in keys {
            let Some(d) = self.data.get(&key) else {
                continue;
            };
            defs.font_data.insert(key.clone(), d.clone());
            let mut list = vec![key.clone()];
            list.extend(self.fallback_names.iter().cloned());
            list.extend(base_prop.iter().cloned());
            defs.families
                .insert(FontFamily::Name(key.as_str().into()), list);
        }
        ctx.set_fonts(defs);
    }
}

//! Descubrimiento de fuentes del sistema (Windows, macOS y Linux) con `fontdb`.

use fontdb::{Database, Family, Query, Stretch, Style, Weight};

pub struct Face {
    pub data: Vec<u8>,
    pub index: u32,
    pub bold: bool,
    pub italic: bool,
}

pub struct SysFonts {
    pub db: Database,
    /// Familias instaladas, ordenadas alfabéticamente.
    pub families: Vec<String>,
    pub sans: String,
    pub serif: String,
    pub mono: String,
}

/// Familias candidatas para cubrir otros alfabetos (CJK, árabe, hebreo, devanagari, tailandés…).
pub const FALLBACKS: &[&str] = &[
    "Noto Sans CJK SC",
    "Noto Sans CJK JP",
    "Microsoft YaHei",
    "PingFang SC",
    "Hiragino Sans",
    "Yu Gothic",
    "Malgun Gothic",
    "WenQuanYi Micro Hei",
    "Noto Sans Arabic",
    "Noto Sans Hebrew",
    "Noto Sans Devanagari",
    "Nirmala UI",
    "Noto Sans Thai",
    "Leelawadee UI",
    "Segoe UI Symbol",
    "Noto Sans Symbols",
    "Arial Unicode MS",
    "DejaVu Sans",
    "Noto Sans",
    "Arial",
];

impl SysFonts {
    pub fn load() -> Self {
        let mut db = Database::new();
        db.load_system_fonts();
        let mut families: Vec<String> = db
            .faces()
            .filter_map(|f| f.families.first().map(|(n, _)| n.clone()))
            .collect();
        families.sort_by_key(|s| s.to_lowercase());
        families.dedup();
        let mut s = SysFonts {
            db,
            families,
            sans: String::new(),
            serif: String::new(),
            mono: String::new(),
        };
        s.sans = s.first_of(&[
            "Segoe UI",
            "Helvetica Neue",
            "Arial",
            "Liberation Sans",
            "DejaVu Sans",
            "Noto Sans",
            "Ubuntu",
            "Cantarell",
        ]);
        s.serif = s.first_of(&[
            "Times New Roman",
            "Georgia",
            "Liberation Serif",
            "DejaVu Serif",
            "Noto Serif",
            "Times",
        ]);
        s.mono = s.first_of(&[
            "Consolas",
            "Menlo",
            "Liberation Mono",
            "DejaVu Sans Mono",
            "Noto Sans Mono",
            "Courier New",
            "Courier",
        ]);
        s
    }

    pub fn has(&self, family: &str) -> bool {
        self.families.iter().any(|f| f.eq_ignore_ascii_case(family))
    }

    fn first_of(&self, names: &[&str]) -> String {
        names
            .iter()
            .find(|n| self.has(n))
            .map(|s| s.to_string())
            .unwrap_or_default()
    }

    /// Fallbacks disponibles en este sistema.
    pub fn fallbacks(&self) -> Vec<String> {
        FALLBACKS
            .iter()
            .filter(|n| self.has(n))
            .map(|s| s.to_string())
            .collect()
    }

    pub fn face(&self, family: &str, bold: bool, italic: bool) -> Option<Face> {
        if !self.has(family) {
            return None;
        }
        let q = Query {
            families: &[Family::Name(family)],
            weight: if bold { Weight::BOLD } else { Weight::NORMAL },
            stretch: Stretch::Normal,
            style: if italic { Style::Italic } else { Style::Normal },
        };
        let id = self.db.query(&q)?;
        let info = self.db.face(id)?;
        let (rb, ri) = (info.weight.0 >= 600, info.style != Style::Normal);
        let (data, index) = self.db.with_face_data(id, |d, i| (d.to_vec(), i))?;
        Some(Face {
            data,
            index,
            bold: rb,
            italic: ri,
        })
    }
}

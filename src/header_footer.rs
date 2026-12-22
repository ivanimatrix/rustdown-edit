//! Cabeceras y pies de página: marcadores de posición y utilidades comunes
//! para el editor y los exportadores (HTML, PDF y DOCX).

use crate::model::{Doc, Settings};

/// Fecha actual en formato ISO `AAAA-MM-DD` (UTC, sin dependencias externas).
pub fn today_iso() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    // Algoritmo civil_from_days (Howard Hinnant).
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let y = y + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}")
}

/// Sustituye los marcadores de posición de una cabecera o pie.
///
/// Marcadores admitidos: `{page}`, `{pages}`, `{title}` y `{date}`.
/// Si `pages` es 0 (aún desconocido), `{pages}` se deja vacío.
pub fn expand(text: &str, page: usize, pages: usize, title: &str, date: &str) -> String {
    let pages_s = if pages == 0 {
        String::new()
    } else {
        pages.to_string()
    };
    text.replace("{page}", &page.to_string())
        .replace("{pages}", &pages_s)
        .replace("{title}", title)
        .replace("{date}", date)
}

/// Indica si una página (1-based) debe mostrar cabecera y pie.
pub fn visible_on_page(page: usize, skip_pages: u32) -> bool {
    page > skip_pages as usize
}

/// Fragmento de una plantilla de cabecera/pie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token<'a> {
    Text(&'a str),
    Page,
    Pages,
    Title,
    Date,
}

/// Divide una plantilla en texto literal y marcadores de posición.
pub fn tokens(text: &str) -> Vec<Token<'_>> {
    let mut out = vec![];
    let mut i = 0;
    let mut lit_start = 0;
    while i < text.len() {
        if text.as_bytes()[i] == b'{' {
            let after = &text[i..];
            let (tok, len) = if after.starts_with("{page}") {
                (Some(Token::Page), 6)
            } else if after.starts_with("{pages}") {
                (Some(Token::Pages), 7)
            } else if after.starts_with("{title}") {
                (Some(Token::Title), 7)
            } else if after.starts_with("{date}") {
                (Some(Token::Date), 6)
            } else {
                (None, 0)
            };
            if let Some(tok) = tok {
                if i > lit_start {
                    out.push(Token::Text(&text[lit_start..i]));
                }
                out.push(tok);
                i += len;
                lit_start = i;
                continue;
            }
        }
        i += 1;
    }
    if lit_start < text.len() {
        out.push(Token::Text(&text[lit_start..]));
    }
    out
}

impl Settings {
    /// ¿Hay cabecera o pie configurados como texto legado?
    pub fn has_header_footer(&self) -> bool {
        !self.header.trim().is_empty() || !self.footer.trim().is_empty()
    }

    /// ¿Alguno de los textos usa el marcador `{pages}`?
    pub fn header_footer_needs_page_count(&self) -> bool {
        self.header.contains("{pages}") || self.footer.contains("{pages}")
    }
}

impl Doc {
    /// ¿Hay cabecera o pie, en bloques enriquecidos o en el formato legado?
    pub fn has_header_footer(&self) -> bool {
        self.has_rich_header()
            || self.has_rich_footer()
            || self.settings.has_header_footer()
    }

    /// Texto efectivo de la cabecera (bloques enriquecidos o cadena legada).
    pub fn effective_header_text(&self) -> String {
        if self.has_rich_header() {
            self.header_text()
        } else {
            self.settings.header.clone()
        }
    }

    /// Texto efectivo del pie (bloques enriquecidos o cadena legada).
    pub fn effective_footer_text(&self) -> String {
        if self.has_rich_footer() {
            self.footer_text()
        } else {
            self.settings.footer.clone()
        }
    }

    /// ¿Se usa `{pages}` en la cabecera o el pie efectivos?
    pub fn header_footer_needs_page_count(&self) -> bool {
        self.effective_header_text().contains("{pages}")
            || self.effective_footer_text().contains("{pages}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_placeholders() {
        let s = expand("Página {page} de {pages} — {title} ({date})", 2, 5, "Informe", "2026-12-20");
        assert_eq!(s, "Página 2 de 5 — Informe (2026-12-20)");
    }

    #[test]
    fn unknown_page_count_is_empty() {
        assert_eq!(expand("{pages}", 1, 0, "T", "D"), "");
    }

    #[test]
    fn skip_pages_visibility() {
        assert!(visible_on_page(1, 0));
        assert!(!visible_on_page(1, 1));
        assert!(!visible_on_page(2, 2));
        assert!(visible_on_page(3, 2));
    }
}

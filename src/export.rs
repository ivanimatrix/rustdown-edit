//! Exportadores: HTML, PDF, DOCX y texto plano. Conservan fuentes, colores y tamaños.

use crate::highlight;
use crate::images;
use crate::markdown::css_color;
use crate::model::*;
use crate::sysfonts::SysFonts;
use std::collections::HashMap;
use std::path::Path;

fn html_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Filtra esquemas peligrosos en URLs exportadas (p. ej. `javascript:`).
/// Devuelve cadena vacía si la URL no es segura; las relativas y http/https/mailto/tel se permiten.
fn safe_url(url: &str, image: bool) -> String {
    let t = url.trim();
    let clean: String = t
        .chars()
        .filter(|c| !c.is_whitespace() && !c.is_control())
        .collect();
    let lower = clean.to_ascii_lowercase();
    let boundary = lower
        .find(|c| c == '/' || c == '?' || c == '#')
        .unwrap_or(lower.len());
    if let Some(i) = lower.find(':') {
        if i < boundary {
            let scheme = &lower[..i];
            let ok = matches!(scheme, "http" | "https" | "mailto" | "tel")
                || (image && scheme == "data" && lower.starts_with("data:image/"));
            if !ok {
                return String::new();
            }
        }
    }
    t.to_string()
}

fn default_font<'a>(doc: &'a Doc, sys: Option<&'a SysFonts>) -> &'a str {
    if !doc.settings.font.is_empty() {
        &doc.settings.font
    } else {
        sys.map(|s| s.sans.as_str()).unwrap_or("")
    }
}

// ───────────────────────────── HTML ─────────────────────────────

/// Convierte referencias de nota al pie (`[^etiqueta]`) en enlaces internos al bloque
/// de definición (`#fn-etiqueta`). El texto recibido ya está escapado para HTML.
fn link_footnote_refs(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find("[^") {
        if let Some(j) = rest[i + 2..].find(']') {
            let end = i + 2 + j;
            let label = &rest[i + 2..end];
            if !label.is_empty() && !label.contains('<') && !label.contains('>') {
                out.push_str(&rest[..i]);
                out.push_str(&format!(
                    "<sup><a href=\"#fn-{label}\">{}</a></sup>",
                    &rest[i..=end]
                ));
                rest = &rest[end + 1..];
                continue;
            }
        }
        out.push_str(&rest[..i + 2]);
        rest = &rest[i + 2..];
    }
    out.push_str(rest);
    out
}

/// Estilos CSS de alineación/sangría/interlineado/espaciado de un bloque.
fn block_style_with(b: &Block, force_align: bool) -> String {
    let mut st: Vec<String> = vec![];
    if force_align || b.align != Align::Left {
        st.push(format!(
            "text-align:{}",
            match b.align {
                Align::Left => "left",
                Align::Center => "center",
                Align::Right => "right",
            }
        ));
    }
    if b.indent > 0 {
        st.push(format!("margin-left:{}em", b.indent.min(8)));
    }
    if b.line_spacing >= 100 {
        st.push(format!("line-height:{}%", b.line_spacing.clamp(100, 250)));
    }
    if b.space_after > 0 {
        st.push(format!("margin-bottom:{}pt", b.space_after.min(72)));
    }
    if st.is_empty() {
        String::new()
    } else {
        format!(" style=\"{}\"", st.join(";"))
    }
}

fn block_style(b: &Block) -> String {
    block_style_with(b, false)
}

fn runs_html(doc: &Doc, b: &Block) -> String {
    runs_html_expanded(doc, b, None)
}

/// Como `runs_html`, pero expande los marcadores de cabecera/pie (`{page}`,
/// `{pages}`, `{title}`, `{date}`) cuando se indica `hf`.
fn runs_html_expanded(
    doc: &Doc,
    b: &Block,
    hf: Option<(usize, usize, &str, &str)>,
) -> String {
    let mut o = String::new();
    for (text, f) in b.runs() {
        let text = match hf {
            Some((page, pages, title, date)) => {
                crate::header_footer::expand(&text, page, pages, title, date)
            }
            None => text,
        };
        let mut s = html_esc(&text).replace('\n', "<br>");
        if !f.code && !f.math && f.link == 0 {
            s = link_footnote_refs(&s);
        }
        if f.code {
            s = format!("<code>{}</code>", s);
        }
        if f.bold {
            s = format!("<strong>{}</strong>", s);
        }
        if f.italic {
            s = format!("<em>{}</em>", s);
        }
        if f.underline {
            s = format!("<u>{}</u>", s);
        }
        if f.strike {
            s = format!("<s>{}</s>", s);
        }
        if f.highlight {
            s = format!("<mark>{}</mark>", s);
        }
        if f.sup {
            s = format!("<sup>{}</sup>", s);
        }
        if f.sub {
            s = format!("<sub>{}</sub>", s);
        }
        if f.math {
            s = format!("<code class=\"math\">{}</code>", s);
        }
        if f.link != 0 {
            s = format!(
                "<a href=\"{}\">{}</a>",
                html_esc(&safe_url(doc.link_url(f.link), false)),
                s
            );
        }
        let mut st = vec![];
        if let Some(c) = f.color {
            st.push(format!("color:{}", css_color(c)));
        }
        if f.font != 0 {
            st.push(format!(
                "font-family:'{}'",
                doc.font_name(f.font).replace('\'', "")
            ));
        }
        if f.size != 0 {
            st.push(format!("font-size:{}pt", f.size));
        }
        if !st.is_empty() {
            s = format!("<span style=\"{}\">{}</span>", st.join(";"), s);
        }
        o.push_str(&s);
    }
    o
}

/// Líneas de un bloque de código con el color de sintaxis de cada fragmento (para PDF y DOCX).
fn code_lines(lang: &str, text: &str) -> Vec<Vec<(String, Fmt)>> {
    let mut lines: Vec<Vec<(String, Fmt)>> = vec![vec![]];
    for (frag, tok) in highlight::tokens(lang, text) {
        let f = Fmt {
            color: highlight::tok_color(tok),
            ..Default::default()
        };
        for (i, part) in frag.split('\n').enumerate() {
            if i > 0 {
                lines.push(vec![]);
            }
            if !part.is_empty() {
                lines
                    .last_mut()
                    .unwrap()
                    .push((part.replace('\t', "    "), f));
            }
        }
    }
    lines
}

fn code_html(lang: &str, text: &str) -> String {
    highlight::tokens(lang, text)
        .into_iter()
        .map(|(s, t)| match highlight::tok_color(t) {
            Some(c) => format!(
                "<span style=\"color:{}\">{}</span>",
                css_color(c),
                html_esc(&s)
            ),
            None => html_esc(&s),
        })
        .collect()
}

/// Escapa un texto para usarlo dentro de una cadena CSS.
fn css_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\A "),
            '\r' => {}
            c if c.is_control() => out.push_str(&format!("\\{:x} ", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Expresión CSS `content` para una cabecera/pie: intercala texto literal con
/// los contadores `counter(page)` y `counter(pages)`.
fn css_page_content(template: &str, title: &str, date: &str) -> String {
    let mut parts: Vec<String> = vec![];
    let mut lit = String::new();
    let mut rest = template;
    while let Some(i) = rest.find('{') {
        lit.push_str(&rest[..i]);
        let after = &rest[i..];
        let (token, len) = if after.starts_with("{page}") {
            ("page", 6)
        } else if after.starts_with("{pages}") {
            ("pages", 7)
        } else if after.starts_with("{title}") {
            ("title", 7)
        } else if after.starts_with("{date}") {
            ("date", 6)
        } else {
            ("", 0)
        };
        if len == 0 {
            lit.push('{');
            rest = &after[1..];
            continue;
        }
        if !lit.is_empty() {
            parts.push(format!("\"{}\"", css_escape(&lit)));
            lit.clear();
        }
        match token {
            "page" => parts.push("counter(page)".into()),
            "pages" => parts.push("counter(pages)".into()),
            "title" => lit.push_str(title),
            "date" => lit.push_str(date),
            _ => {}
        }
        rest = &after[len..];
    }
    lit.push_str(rest);
    if !lit.is_empty() {
        parts.push(format!("\"{}\"", css_escape(&lit)));
    }
    if parts.is_empty() {
        "\"\"".into()
    } else {
        parts.join(" ")
    }
}

fn align_css(a: Align) -> &'static str {
    match a {
        Align::Left => "left",
        Align::Center => "center",
        Align::Right => "right",
    }
}

/// Renderiza los bloques enriquecidos de una cabecera o pie a HTML. Admite los
/// mismos elementos que el contenido principal (texto con formato, imágenes,
/// tablas, listas, citas, código…).
fn hf_blocks_html<'a>(
    doc: &Doc,
    blocks: impl Iterator<Item = &'a Block>,
    base: Option<&Path>,
) -> String {
    let mut o = String::new();
    let blocks: Vec<&Block> = blocks.collect();
    let title = title_of(doc);
    let date = crate::header_footer::today_iso();
    // En la vista previa/primera página de HTML los marcadores se resuelven con
    // los mismos valores que en la cabecera legada (página 1 de 1).
    let hf = Some((1usize, 1usize, title.as_str(), date.as_str()));
    let run_html = |b: &Block| runs_html_expanded(doc, b, hf);
    for (bi, b) in blocks.iter().enumerate() {
        match b.kind {
            Kind::Para => {
                let style = block_style_with(b, true);
                if b.text.is_empty() {
                    o.push_str(&format!("<p{}>&nbsp;</p>\n", style));
                } else {
                    o.push_str(&format!("<p{}>{}</p>\n", style, run_html(b)));
                }
            }
            Kind::Heading(n) => {
                let n = n.clamp(1, 6);
                o.push_str(&format!(
                    "<h{n}{}>{}</h{n}>\n",
                    block_style_with(b, true),
                    run_html(b)
                ));
            }
            Kind::Quote => {
                o.push_str(&format!(
                    "<blockquote{}><p>{}</p></blockquote>\n",
                    block_style_with(b, true),
                    run_html(b)
                ));
            }
            Kind::Bullet | Kind::Ordered => {
                let tag = if b.kind == Kind::Ordered { "ol" } else { "ul" };
                let open = bi == 0
                    || !matches!(blocks[bi - 1].kind, Kind::Bullet | Kind::Ordered);
                if open {
                    o.push_str(&format!("<{tag}>\n"));
                }
                let mark = if let Some(c) = b.task {
                    if c {
                        "<input type=\"checkbox\" disabled checked> "
                    } else {
                        "<input type=\"checkbox\" disabled> "
                    }
                } else {
                    ""
                };
                o.push_str(&format!("<li>{}{}</li>\n", mark, run_html(b)));
                let close = bi + 1 >= blocks.len()
                    || !matches!(blocks[bi + 1].kind, Kind::Bullet | Kind::Ordered);
                if close {
                    o.push_str(&format!("</{tag}>\n"));
                }
            }
            Kind::Code => {
                let cls = if b.lang.is_empty() {
                    String::new()
                } else {
                    format!(" class=\"language-{}\"", html_esc(&b.lang))
                };
                o.push_str(&format!(
                    "<pre><code{}>{}</code></pre>\n",
                    cls,
                    code_html(
                        &b.lang,
                        &crate::header_footer::expand(
                            &b.text,
                            1,
                            1,
                            &title,
                            &date,
                        )
                    )
                ));
            }
            Kind::Rule => o.push_str("<hr>\n"),
            Kind::Table => {
                if let Some(t) = &b.table {
                    o.push_str("<table>\n");
                    for (ri, row) in t.rows.iter().enumerate() {
                        o.push_str(if ri == 0 { "<thead><tr>" } else { "<tr>" });
                        for (ci, c) in row.iter().enumerate() {
                            let tag = if ri == 0 { "th" } else { "td" };
                            o.push_str(&format!(
                                "<{tag} style=\"text-align:{}\">{}</{tag}>",
                                align_css(t.aligns.get(ci).copied().unwrap_or_default()),
                                run_html(c)
                            ));
                        }
                        o.push_str(if ri == 0 {
                            "</tr></thead>\n<tbody>\n"
                        } else {
                            "</tr>\n"
                        });
                    }
                    o.push_str("</tbody>\n</table>\n");
                }
            }
            Kind::Image => {
                if let Some(im) = &b.image {
                    if !images::is_safe_image_ref(&im.src, base) {
                        continue;
                    }
                    let path = images::resolve(&im.src, base);
                    let src = if path.is_file() {
                        images::data_uri(&path).unwrap_or_else(|| im.src.clone())
                    } else {
                        im.src.clone()
                    };
                    let caption_text = if !im.caption.is_empty() {
                        run_html(b)
                    } else if !b.text.trim().is_empty() {
                        html_esc(&crate::header_footer::expand(
                            &b.text,
                            1,
                            1,
                            &title,
                            &date,
                        ))
                    } else {
                        String::new()
                    };
                    let caption = if caption_text.is_empty() {
                        String::new()
                    } else {
                        format!("<figcaption>{}</figcaption>", caption_text)
                    };
                    o.push_str(&format!(
                        "<figure style=\"text-align:{};width:{}%\"><img src=\"{}\" alt=\"{}\" style=\"width:{}%\">",
                        match im.align {
                            Align::Left => "left",
                            Align::Center => "center",
                            Align::Right => "right",
                        },
                        im.scale,
                        html_esc(&safe_url(&src, true)),
                        html_esc(&crate::header_footer::expand(
                            &im.alt,
                            1,
                            1,
                            &title,
                            &date,
                        )),
                        im.scale
                    ));
                    o.push_str(&caption);
                    o.push_str("</figure>\n");
                }
            }
        }
    }
    o
}

pub fn to_html(doc: &Doc, base: Option<&Path>) -> String {
    let st = &doc.settings;
    let (w, h) = st.page_mm();
    let font = if st.font.is_empty() {
        "system-ui, 'Segoe UI', Helvetica, Arial, sans-serif".to_string()
    } else {
        format!("'{}', system-ui, sans-serif", st.font.replace('\'', ""))
    };
    let doc_title = title_of(doc);
    let date = crate::header_footer::today_iso();
    let rich_header = doc.has_rich_header();
    let rich_footer = doc.has_rich_footer();
    let header_tpl = doc.effective_header_text();
    let footer_tpl = doc.effective_footer_text();
    let has_header = !header_tpl.trim().is_empty();
    let has_footer = !footer_tpl.trim().is_empty();
    // Cabecera/pie para impresión mediante cajas de margen de CSS Paged Media.
    let hf_css = if has_header || has_footer {
        let mut r = String::from("@page {\n");
        if has_header {
            r += &format!(
                "  @top-center {{ content: {}; font-family: {font}; font-size: 9pt; color: #666; }}\n",
                css_page_content(&header_tpl, &doc_title, &date)
            );
        }
        if has_footer {
            r += &format!(
                "  @bottom-center {{ content: {}; font-family: {font}; font-size: 9pt; color: #666; }}\n",
                css_page_content(&footer_tpl, &doc_title, &date)
            );
        }
        r += "}\n";
        // Omitir las primeras N páginas. `:first` es estándar; `:nth()` es la
        // sintaxis de GCPM que admiten algunos motores de impresión.
        if st.skip_pages > 0 {
            for i in 1..=(st.skip_pages.min(999) as usize) {
                let sel = if i == 1 {
                    "@page :first".to_string()
                } else {
                    format!("@page :nth({i})")
                };
                r += &format!("{sel} {{");
                if has_header {
                    r += " @top-center { content: none; }";
                }
                if has_footer {
                    r += " @bottom-center { content: none; }";
                }
                r += " }\n";
            }
        }
        r
    } else {
        String::new()
    };
    let css = if st.mode == ViewMode::Page {
        format!(
            "@page {{ size: {w}mm {h}mm; margin: {m}mm }}\n\
             body {{ margin:0; background:#e6e8ec }}\n\
             .page {{ box-sizing:border-box; width:{w}mm; min-height:{h}mm; margin:16px auto; padding:{m}mm; background:#fff; box-shadow:0 2px 12px rgba(0,0,0,.25) }}\n\
             @media print {{ body {{ background:none }} .page {{ width:auto; min-height:0; margin:0; padding:0; box-shadow:none }} .doc-header,.doc-footer {{ display:none }} }}\n{hf_css}",
            w = crate::markdown::trim_f(w), h = crate::markdown::trim_f(h), m = crate::markdown::trim_f(st.margin_mm), hf_css = hf_css
        )
    } else {
        format!(
            "body {{ margin:0 }} .page {{ max-width:860px; margin:0 auto; padding:32px 24px }}\n@media print {{ .page {{ max-width:none; padding:0 }} .doc-header,.doc-footer {{ display:none }} }}\n{hf_css}"
        )
    };
    let mono = "ui-monospace, Consolas, Menlo, 'Courier New', monospace";
    // Cabecera/pie visibles en pantalla (la página 1 se omite si skip_pages > 0).
    let screen_header = if rich_header && st.skip_pages == 0 {
        format!(
            "<header class=\"doc-header\">{}</header>\n",
            hf_blocks_html(doc, doc.header_blocks(), base)
        )
    } else if has_header && !rich_header && st.skip_pages == 0 {
        let text = html_esc(&crate::header_footer::expand(
            &header_tpl,
            1,
            1,
            &doc_title,
            &date,
        ))
        .replace('\n', "<br>");
        format!("<header class=\"doc-header\">{text}</header>\n")
    } else {
        String::new()
    };
    let screen_footer = if rich_footer && st.skip_pages == 0 {
        format!(
            "<footer class=\"doc-footer\">{}</footer>\n",
            hf_blocks_html(doc, doc.footer_blocks(), base)
        )
    } else if has_footer && !rich_footer && st.skip_pages == 0 {
        let text = html_esc(&crate::header_footer::expand(
            &footer_tpl,
            1,
            1,
            &doc_title,
            &date,
        ))
        .replace('\n', "<br>");
        format!("<footer class=\"doc-footer\">{text}</footer>\n")
    } else {
        String::new()
    };
    let mut o = format!(
        "<!DOCTYPE html>\n<html lang=\"{lang}\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{title}</title>\n<style>\n{css}\n\
         .page {{ font-family:{font}; font-size:{size}pt; line-height:1.5; color:#111; overflow-wrap:anywhere }}\n\
         .page h1 {{ font-size:2em }} .page h2 {{ font-size:1.6em }} .page h3 {{ font-size:1.35em }} .page h4 {{ font-size:1.15em }} .page h5,.page h6 {{ font-size:1em }}\n\
         .page h1,.page h2,.page h3,.page h4,.page h5,.page h6 {{ line-height:1.25; margin:.8em 0 .4em }}\n\
         .page p {{ margin:0 0 .6em }} .page blockquote {{ margin:.6em 0; padding:.1em 1em; border-left:4px solid #bbb; color:#444 }}\n\
         .page pre {{ background:#f3f4f6; border:1px solid #ddd; padding:.7em 1em; border-radius:4px; overflow-x:auto; font-size:.9em }}\n\
         .page code {{ font-family:{mono}; background:#f3f4f6; padding:0 .25em; border-radius:3px }} .page pre code {{ background:none; padding:0 }}\n\
         .page hr {{ border:0; border-top:1px solid #999; margin:1em 0 }} .page li {{ margin:.15em 0 }}\n\
         .page table {{ border-collapse:collapse; margin:.6em 0; max-width:100% }} .page th,.page td {{ border:1px solid #888; padding:.3em .6em; vertical-align:top }} .page th {{ background:#f0f1f3 }}\n\
         .page figure {{ margin:.8em 0 }} .page figure img {{ max-width:100%; height:auto }} .page figcaption {{ font-size:.85em; color:#555; margin-top:.3em }}\n\
         .page .doc-header {{ text-align:center; font-size:.75em; color:#555; margin-bottom:1em; padding-bottom:.3em; border-bottom:1px solid #ddd }}\n\
         .page .doc-footer {{ text-align:center; font-size:.75em; color:#555; margin-top:1.5em; padding-top:.3em; border-top:1px solid #ddd }}\n\
         </style>\n</head>\n<body>\n<div class=\"page\">\n{screen_header}",
        lang = html_esc(&st.lang), title = html_esc(&doc_title), css = css, font = font, size = crate::markdown::trim_f(st.size), mono = mono, screen_header = screen_header
    );
    let mut lists: Vec<bool> = vec![];
    let mut in_quote = false;
    // Numeración de figuras y tablas.
    let caption_nums = if st.numbering {
        doc.caption_numbers()
    } else {
        vec![]
    };
    let (fig_lbl, tab_lbl) = numbering_labels(&st.lang);
    let mut heading_ids: HashMap<String, usize> = HashMap::new();
    let close_lists = |o: &mut String, lists: &mut Vec<bool>, keep: usize| {
        while lists.len() > keep {
            let ordered = lists.pop().unwrap();
            o.push_str(if ordered {
                "</li></ol>\n"
            } else {
                "</li></ul>\n"
            });
        }
    };
    for (bi, b) in doc
        .blocks
        .iter()
        .enumerate()
        .filter(|(_, b)| b.zone == Zone::Body)
    {
        if b.kind != Kind::Quote && in_quote {
            o.push_str("</blockquote>\n");
            in_quote = false;
        }
        if !b.kind.is_list() {
            close_lists(&mut o, &mut lists, 0);
        }
        match b.kind {
            Kind::Para => {
                if let Some(label) = &b.footnote {
                    let cont = bi > 0 && doc.blocks[bi - 1].footnote == b.footnote;
                    if cont {
                        o.push_str(&format!(
                            "<p class=\"footnote-cont\">{}</p>\n",
                            runs_html(doc, b)
                        ));
                    } else {
                        o.push_str(&format!(
                            "<p class=\"footnote\" id=\"fn-{}\"><sup>{}</sup> {}</p>\n",
                            html_esc(label),
                            html_esc(label),
                            runs_html(doc, b)
                        ));
                    }
                } else if b.text.is_empty() {
                    o.push_str(&format!("<p{}>&nbsp;</p>\n", block_style(b)))
                } else {
                    o.push_str(&format!("<p{}>{}</p>\n", block_style(b), runs_html(doc, b)))
                }
            }
            Kind::Heading(n) => {
                let n = n.clamp(1, 6);
                let id = if b.text.is_empty() {
                    String::new()
                } else {
                    crate::markdown::unique_heading_id(
                        b.text.lines().next().unwrap_or(""),
                        &mut heading_ids,
                    )
                };
                let st = block_style(b);
                if id.is_empty() {
                    o.push_str(&format!("<h{n}{st}>{}</h{n}>\n", runs_html(doc, b)));
                } else {
                    o.push_str(&format!(
                        "<h{n} id=\"{}\"{st}>{}</h{n}>\n",
                        html_esc(&id),
                        runs_html(doc, b)
                    ));
                }
            }
            Kind::Quote => {
                if !in_quote {
                    o.push_str("<blockquote>\n");
                    in_quote = true;
                }
                o.push_str(&format!("<p>{}</p>\n", runs_html(doc, b)));
            }
            Kind::Bullet | Kind::Ordered => {
                let ordered = b.kind == Kind::Ordered;
                let depth = ((b.level as usize) + 1).min(lists.len() + 1);
                close_lists(&mut o, &mut lists, depth);
                if lists.len() == depth {
                    if lists[depth - 1] != ordered {
                        close_lists(&mut o, &mut lists, depth - 1);
                        lists.push(ordered);
                        o.push_str(if ordered { "<ol>\n<li>" } else { "<ul>\n<li>" });
                    } else {
                        o.push_str("</li>\n<li>");
                    }
                } else {
                    lists.push(ordered);
                    o.push_str(if ordered { "<ol>\n<li>" } else { "<ul>\n<li>" });
                }
                if let Some(checked) = b.task {
                    o.push_str(if checked {
                        "<input type=\"checkbox\" disabled checked> "
                    } else {
                        "<input type=\"checkbox\" disabled> "
                    });
                }
                o.push_str(&runs_html(doc, b));
            }
            Kind::Code => {
                let cls = if b.lang.is_empty() {
                    String::new()
                } else {
                    format!(" class=\"language-{}\"", html_esc(&b.lang))
                };
                o.push_str(&format!(
                    "<pre><code{}>{}</code></pre>\n",
                    cls,
                    code_html(&b.lang, &b.text)
                ));
            }
            Kind::Rule => o.push_str("<hr>\n"),
            Kind::Table => {
                if let Some(t) = &b.table {
                    // Leyenda de tabla con numeración.
                    if !t.caption.is_empty() {
                        let num = caption_nums.get(bi).map(|(f, t)| *t).unwrap_or(0);
                        let prefix = if num > 0 {
                            format!("{} {}: ", tab_lbl, num)
                        } else {
                            String::new()
                        };
                        o.push_str(&format!(
                            "<p class=\"table-caption\">{}{}</p>\n",
                            prefix,
                            html_esc(&t.caption)
                        ));
                    }
                    o.push_str("<table>\n");
                    for (ri, row) in t.rows.iter().enumerate() {
                        o.push_str(if ri == 0 { "<thead><tr>" } else { "<tr>" });
                        for (ci, c) in row.iter().enumerate() {
                            let tag = if ri == 0 { "th" } else { "td" };
                            o.push_str(&format!(
                                "<{tag} style=\"text-align:{}\">{}</{tag}>",
                                align_css(t.aligns.get(ci).copied().unwrap_or_default()),
                                runs_html(doc, c)
                            ));
                        }
                        o.push_str(if ri == 0 {
                            "</tr></thead>\n<tbody>\n"
                        } else {
                            "</tr>\n"
                        });
                    }
                    o.push_str("</tbody>\n</table>\n");
                }
            }
            Kind::Image => {
                if let Some(im) = &b.image {
                    // Seguridad: ignorar referencias inseguras (path traversal, archivos sensibles)
                    if !images::is_safe_image_ref(&im.src, base) {
                        continue;
                    }
                    let path = images::resolve(&im.src, base);
                    let src = if path.is_file() {
                        images::data_uri(&path).unwrap_or_else(|| im.src.clone())
                    } else {
                        im.src.clone()
                    };
                    let natural = images::dims(&path).map(|d| d.0).unwrap_or(0);
                    let maxw = if natural > 0 {
                        format!(";max-width:{}px", natural)
                    } else {
                        String::new()
                    };
                    let align_style = match im.align {
                        Align::Left => "float:left",
                        Align::Center => "display:block;margin:auto",
                        Align::Right => "float:right",
                    };
                    let caption_text = if !im.caption.is_empty() {
                        runs_html(doc, b)
                    } else if !b.text.trim().is_empty() {
                        html_esc(&b.text)
                    } else {
                        String::new()
                    };
                    let caption = if !caption_text.is_empty() {
                        let mut cap = caption_text;
                        if st.numbering && !b.text.trim().is_empty() {
                            let num = caption_nums.get(bi).map(|(f, _)| *f).unwrap_or(0);
                            if num > 0 {
                                cap = format!("{} {}: {}", fig_lbl, num, cap);
                            }
                        }
                        format!("<figcaption>{}</figcaption>", cap)
                    } else {
                        String::new()
                    };
                    o.push_str(&format!(
                        "<figure style=\"text-align:{};width:{}%\"><img src=\"{}\" alt=\"{}\" style=\"width:{}%;{}\">",
                        match im.align {
                            Align::Left => "left",
                            Align::Center => "center",
                            Align::Right => "right",
                        },
                        im.scale,
                        html_esc(&safe_url(&src, true)),
                        html_esc(&im.alt),
                        im.scale,
                        align_style,
                    ));
                    o.push_str(&caption);
                    o.push_str("</figure>\n");
                }
            }
        }
    }
    close_lists(&mut o, &mut lists, 0);
    if in_quote {
        o.push_str("</blockquote>\n");
    }
    o.push_str(&screen_footer);
    o.push_str("</div>\n</body>\n</html>\n");
    o
}

pub(crate) fn title_of(doc: &Doc) -> String {
    doc.body_blocks()
        .find(|b| matches!(b.kind, Kind::Heading(_)) && !b.text.is_empty())
        .map(|b| b.text.lines().next().unwrap_or("").to_string())
        .unwrap_or_else(|| "Documento".into())
}

// ───────────────────────────── Texto plano ─────────────────────────────

pub fn to_text(doc: &Doc) -> String {
    let nums = doc.numbering();
    let mut o = String::new();
    for (i, b) in doc.blocks.iter().enumerate() {
        if b.zone != Zone::Body {
            continue;
        }
        match b.kind {
            Kind::Bullet => o.push_str(&format!("{}• {}\n", "  ".repeat(b.level as usize), b.text)),
            Kind::Ordered => o.push_str(&format!(
                "{}{}. {}\n",
                "  ".repeat(b.level as usize),
                nums[i],
                b.text
            )),
            Kind::Quote => o.push_str(&format!("> {}\n", b.text)),
            Kind::Rule => o.push_str("----------------------------------------\n"),
            Kind::Heading(_) => o.push_str(&format!("{}\n\n", b.text.to_uppercase())),
            Kind::Code => o.push_str(&format!("{}\n\n", b.text)),
            Kind::Para => o.push_str(&format!("{}\n\n", b.text)),
            Kind::Table => {
                if let Some(t) = &b.table {
                    for row in &t.rows {
                        o.push_str(
                            &row.iter()
                                .map(|c| c.text.replace('\n', " "))
                                .collect::<Vec<_>>()
                                .join("\t"),
                        );
                        o.push('\n');
                    }
                    o.push('\n');
                }
            }
            Kind::Image => o.push_str(&format!("[Imagen: {}]\n\n", b.text)),
        }
        if b.kind.is_list()
            && doc
                .blocks
                .get(i + 1)
                .map(|n| !n.kind.is_list())
                .unwrap_or(true)
        {
            o.push('\n');
        }
    }
    o
}

// ───────────────────────────── DOCX ─────────────────────────────

/// Run de texto con el estilo visual de cabecera/pie (9 pt, gris).
fn docx_hf_text_run(text: &str) -> docx_rs::Run {
    use docx_rs::Run;
    Run::new().add_text(text).size(18).color("666666")
}

/// Campo complejo de Word (PAGE, NUMPAGES) con resultado en caché «1».
fn docx_hf_field_runs(instr: &str) -> Vec<docx_rs::Run> {
    use docx_rs::{FieldCharType, InstrText, Run};
    vec![
        Run::new().add_field_char(FieldCharType::Begin, true),
        Run::new().add_instr_text(InstrText::Unsupported(instr.to_string())),
        Run::new().add_field_char(FieldCharType::Separate, false),
        docx_hf_text_run("1"),
        Run::new().add_field_char(FieldCharType::End, false),
    ]
}

/// Convierte una plantilla de cabecera/pie en runs de Word con campos PAGE/NUMPAGES.
fn docx_hf_runs(template: &str, title: &str, date: &str) -> Vec<docx_rs::Run> {
    use crate::header_footer::Token;
    let mut runs = vec![];
    for tok in crate::header_footer::tokens(template) {
        match tok {
            Token::Text(s) => runs.push(docx_hf_text_run(s)),
            Token::Page => runs.extend(docx_hf_field_runs(" PAGE ")),
            Token::Pages => runs.extend(docx_hf_field_runs(" NUMPAGES ")),
            Token::Title => runs.push(docx_hf_text_run(title)),
            Token::Date => runs.push(docx_hf_text_run(date)),
        }
    }
    runs
}

/// Escapa un texto para incluirlo entre comillas en una instrucción de campo de Word.
fn docx_field_quote(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' | '\r' => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// Párrafo de cabecera/pie. Con `skip_pages > 1` envuelve el contenido en un
/// campo condicional `IF { PAGE } > N` para omitir las primeras páginas.
fn docx_hf_paragraph(template: &str, title: &str, date: &str, skip_pages: u32) -> docx_rs::Paragraph {
    use docx_rs::{AlignmentType, FieldCharType, InstrText, Paragraph, Run};
    let mut p = Paragraph::new().align(AlignmentType::Center);
    if skip_pages > 1 {
        p = p.add_run(Run::new().add_field_char(FieldCharType::Begin, true));
        p = p.add_run(Run::new().add_instr_text(InstrText::Unsupported(" IF ".into())));
        for r in docx_hf_field_runs(" PAGE ") {
            p = p.add_run(r);
        }
        let cond = format!(
            " > {} \"{}\" \"\" ",
            skip_pages,
            docx_field_quote(template)
        );
        p = p.add_run(Run::new().add_instr_text(InstrText::Unsupported(cond)));
        p = p.add_run(Run::new().add_field_char(FieldCharType::Separate, false));
        for r in docx_hf_runs(template, title, date) {
            p = p.add_run(r);
        }
        p = p.add_run(Run::new().add_field_char(FieldCharType::End, false));
    } else {
        for r in docx_hf_runs(template, title, date) {
            p = p.add_run(r);
        }
    }
    p
}

pub fn to_docx(
    doc: &Doc,
    sys: Option<&SysFonts>,
    path: &Path,
    img_base: Option<&Path>,
) -> Result<(), String> {
    use docx_rs::*;
    let st = &doc.settings;
    let (w, h) = st.page_mm();
    let tw = (w * 56.6929) as u32;
    let th = (h * 56.6929) as u32;
    let m = (st.margin_mm * 56.6929) as i32;
    let hf_off = ((st.margin_mm * 0.35).clamp(4.0, 12.0) * 56.6929) as i32;
    let base = default_font(doc, sys).to_string();
    let mono = sys
        .map(|s| s.mono.clone())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Courier New".into());
    let mut d = Docx::new()
        .page_size(tw, th)
        .page_margin(
            PageMargin::new()
                .top(m)
                .bottom(m)
                .left(m)
                .right(m)
                .header(hf_off)
                .footer(hf_off),
        );
    if st.landscape {
        d = d.page_orient(PageOrientationType::Landscape);
    }
    if !base.is_empty() {
        d = d.default_fonts(
            RunFonts::new()
                .ascii(&base)
                .hi_ansi(&base)
                .east_asia(&base)
                .cs(&base),
        );
    }
    d = d.default_size((st.size * 2.0) as usize);

    let make_run =
        |text: &str, f: &Fmt, size: f32, force_bold: bool, default_color: Option<&str>| -> Run {
            let mut r = Run::new();
            for (i, part) in text.split('\n').enumerate() {
                if i > 0 {
                    r = r.add_break(BreakType::TextWrapping);
                }
                r = r.add_text(part);
            }
            if f.bold || force_bold {
                r = r.bold();
            }
            if f.italic {
                r = r.italic();
            }
            if f.underline || f.link != 0 {
                r = r.underline("single");
            }
            if f.strike {
                r = r.strike();
            }
            if f.highlight {
                r = r.highlight("yellow");
            }
            if f.sup {
                r.run_property.vert_align =
                    Some(docx_rs::VertAlign::new(docx_rs::VertAlignType::SuperScript));
            } else if f.sub {
                r.run_property.vert_align =
                    Some(docx_rs::VertAlign::new(docx_rs::VertAlignType::SubScript));
            }
            if f.math {
                r = r.fonts(
                    RunFonts::new()
                        .ascii(&mono)
                        .hi_ansi(&mono)
                        .east_asia(&mono)
                        .cs(&mono),
                );
            }
            if let Some(c) = f.color {
                r = r.color(format!("{:02X}{:02X}{:02X}", c[0], c[1], c[2]));
            } else if f.link != 0 {
                r = r.color("0563C1");
            } else if let Some(c) = default_color {
                r = r.color(c);
            }
            let pt = if f.size != 0 { f.size as f32 } else { size };
            r = r.size((pt * 2.0).round() as usize);
            let fam = if f.code {
                mono.clone()
            } else {
                doc.font_name(f.font).to_string()
            };
            if !fam.is_empty() {
                r = r.fonts(
                    RunFonts::new()
                        .ascii(&fam)
                        .hi_ansi(&fam)
                        .east_asia(&fam)
                        .cs(&fam),
                );
            }
            r
        };

    let nums = doc.numbering();
    let caption_nums = if st.numbering {
        doc.caption_numbers()
    } else {
        vec![]
    };
    let (fig_lbl, tab_lbl) = crate::model::numbering_labels(&st.lang);
    for (i, b) in doc.blocks.iter().enumerate() {
        if b.zone != Zone::Body {
            continue;
        }
        if b.kind == Kind::Table {
            if let Some(tb) = &b.table {
                // Leyenda de tabla con numeración.
                if !tb.caption.is_empty() {
                    let num = caption_nums.get(i).map(|(f, t)| *t).unwrap_or(0);
                    let text = if num > 0 {
                        format!("{} {}: {}", tab_lbl, num, tb.caption)
                    } else {
                        tb.caption.clone()
                    };
                    d = d.add_paragraph(
                        Paragraph::new().align(AlignmentType::Center).add_run(
                            Run::new()
                                .add_text(&text)
                                .bold()
                                .size(((st.size * 0.9) * 2.0).round() as usize),
                        ),
                    );
                }
                let ncols = tb.cols().max(1);
                let colw = ((tw as i32 - 2 * m) / ncols as i32).max(500) as usize;
                let mut rows = vec![];
                for (ri, row) in tb.rows.iter().enumerate() {
                    let mut cells = vec![];
                    for c in 0..ncols {
                        let mut p = Paragraph::new();
                        if let Some(cb) = row.get(c) {
                            for (t, f) in cb.runs() {
                                p = p.add_run(make_run(&t, &f, st.size, ri == 0, None));
                            }
                        }
                        p = p.align(match tb.aligns.get(c) {
                            Some(crate::model::Align::Center) => AlignmentType::Center,
                            Some(crate::model::Align::Right) => AlignmentType::Right,
                            _ => AlignmentType::Left,
                        });
                        cells.push(TableCell::new().add_paragraph(p));
                    }
                    rows.push(TableRow::new(cells));
                }
                d = d.add_table(Table::new(rows).set_grid(vec![colw; ncols]));
                d = d.add_paragraph(Paragraph::new());
            }
            continue;
        }
        if b.kind == Kind::Image {
            if let Some(im) = &b.image {
                // Seguridad: ignorar referencias inseguras
                if !images::is_safe_image_ref(&im.src, img_base) {
                    continue;
                }
                let img_path = images::resolve(&im.src, img_base);
                let mut p = Paragraph::new();
                // Apply alignment to the image paragraph
                p = p.align(match im.align {
                    Align::Center => AlignmentType::Center,
                    Align::Right => AlignmentType::Right,
                    _ => AlignmentType::Left,
                });
                match images::to_png_rgb(&img_path) {
                    Some((png, pw, ph)) => {
                        let content_px = (w - 2.0 * st.margin_mm) * 96.0 / 25.4;
                        let dw = if im.width_mm > 0.0 {
                            (im.width_mm * 96.0 / 25.4) as f32
                        } else {
                            images::display_w(pw as f32, content_px, im.scale)
                        };
                        let dh = if im.height_mm > 0.0 {
                            (im.height_mm * 96.0 / 25.4) * ph.max(1) as f32 / pw.max(1) as f32
                        } else {
                            dw * ph as f32 / pw.max(1) as f32
                        };
                        p = p.add_run(Run::new().add_image(
                            Pic::new(&png).size((dw * 9525.0) as u32, (dh * 9525.0) as u32),
                        ));
                    }
                    None => {
                        p = p.add_run(Run::new().add_text(format!("[{}]", im.src)).color("B43C3C"))
                    }
                }
                d = d.add_paragraph(p);
            }
            // Caption: use caption field or alt field or text
            let caption_text = if let Some(im) = &b.image {
                if !im.caption.is_empty() {
                    &im.caption
                } else if !im.alt.is_empty() {
                    &im.alt
                } else if !b.text.is_empty() {
                    &b.text
                } else {
                    ""
                }
            } else {
                ""
            };
            if !caption_text.is_empty() {
                let mut text = caption_text.to_string();
                if st.numbering {
                    let num = caption_nums.get(i).map(|(f, _)| *f).unwrap_or(0);
                    if num > 0 {
                        text = format!("{} {}: {}", fig_lbl, num, text);
                    }
                }
                d = d.add_paragraph(
                    Paragraph::new().align(AlignmentType::Center).add_run(
                        Run::new()
                            .add_text(text)
                            .color("666666")
                            .size(((st.size * 0.85) * 2.0).round() as usize),
                    ),
                );
            }
            continue;
        }
        let size = doc.base_size(b);
        let force_bold = matches!(b.kind, Kind::Heading(_));
        let default_color = if b.kind == Kind::Quote {
            Some("555555")
        } else {
            None
        };
        let mut spacing = LineSpacing::new()
            .after((if force_bold { 100u32 } else { 120u32 }) + b.space_after as u32 * 20);
        if b.line_spacing >= 100 {
            spacing = spacing
                .line(b.line_spacing.clamp(100, 250) as i32 * 24 / 10)
                .line_rule(LineSpacingType::Auto);
        }
        let mut p = Paragraph::new().line_spacing(spacing).align(match b.align {
            crate::model::Align::Left => AlignmentType::Left,
            crate::model::Align::Center => AlignmentType::Center,
            crate::model::Align::Right => AlignmentType::Right,
        });
        let extra_left = b.indent as i32 * 360;
        match b.kind {
            Kind::Bullet | Kind::Ordered => {
                let marker = if b.kind == Kind::Ordered {
                    format!("{}.", nums[i])
                } else {
                    "•".to_string()
                };
                p = p.indent(
                    Some(720 * (b.level as i32 + 1) + extra_left),
                    Some(SpecialIndentType::Hanging(360)),
                    None,
                    None,
                );
                p = p.add_run(Run::new().add_text(marker).add_tab());
            }
            Kind::Quote => p = p.indent(Some(567 + extra_left), None, None, None),
            Kind::Heading(_) => p = p.keep_next(true),
            _ => {
                if extra_left > 0 {
                    p = p.indent(Some(extra_left), None, None, None);
                }
            }
        }
        match b.kind {
            Kind::Rule => {
                p = p.add_run(
                    Run::new()
                        .add_text("────────────────────────────────")
                        .color("999999"),
                );
            }
            Kind::Code => {
                for (n, line) in code_lines(&b.lang, &b.text).into_iter().enumerate() {
                    if n > 0 {
                        p = p.add_run(Run::new().add_break(BreakType::TextWrapping));
                    }
                    for (frag, f) in line {
                        let mut r = Run::new()
                            .add_text(frag)
                            .fonts(
                                RunFonts::new()
                                    .ascii(&mono)
                                    .hi_ansi(&mono)
                                    .east_asia(&mono)
                                    .cs(&mono),
                            )
                            .size((size * 2.0).round() as usize);
                        if let Some(c) = f.color {
                            r = r.color(format!("{:02X}{:02X}{:02X}", c[0], c[1], c[2]));
                        }
                        p = p.add_run(r);
                    }
                }
            }
            _ => {
                for (t, f) in b.runs() {
                    let r = make_run(&t, &f, size, force_bold, default_color);
                    if f.link != 0 {
                        p = p.add_hyperlink(
                            Hyperlink::new(
                                safe_url(doc.link_url(f.link), false),
                                HyperlinkType::External,
                            )
                            .add_run(r),
                        );
                    } else {
                        p = p.add_run(r);
                    }
                }
            }
        }
        d = d.add_paragraph(p);
    }
    // Cabecera y pie de página: bloques enriquecidos (texto, imágenes, tablas…)
    // o, por compatibilidad, la plantilla de texto legada.
    let has_header = doc.has_rich_header() || !st.header.trim().is_empty();
    let has_footer = doc.has_rich_footer() || !st.footer.trim().is_empty();
    if has_header || has_footer {
        let doc_title = title_of(doc);
        let date = crate::header_footer::today_iso();
        let rich_runs = |text: &str,
                         f: &Fmt,
                         size: f32,
                         force_bold: bool,
                         default_color: Option<&str>|
         -> Vec<Run> {
            use crate::header_footer::Token;
            let mut runs = vec![];
            for tok in crate::header_footer::tokens(text) {
                match tok {
                    Token::Text(s) => {
                        runs.push(make_run(s, f, size, force_bold, default_color));
                    }
                    Token::Page => runs.extend(docx_hf_field_runs(" PAGE ")),
                    Token::Pages => runs.extend(docx_hf_field_runs(" NUMPAGES ")),
                    Token::Title => {
                        runs.push(make_run(&doc_title, f, size, force_bold, default_color));
                    }
                    Token::Date => {
                        runs.push(make_run(&date, f, size, force_bold, default_color));
                    }
                }
            }
            runs
        };
        let hf_para = |b: &Block| -> Paragraph {
            let size = doc.base_size(b);
            let force_bold = matches!(b.kind, Kind::Heading(_));
            let default_color = if b.kind == Kind::Quote {
                Some("555555")
            } else {
                None
            };
            let mut p = Paragraph::new().align(match b.align {
                Align::Left => AlignmentType::Left,
                Align::Center => AlignmentType::Center,
                Align::Right => AlignmentType::Right,
            });
            match b.kind {
                Kind::Rule => {
                    p = p.add_run(Run::new().add_text("────────────").color("999999"));
                }
                Kind::Code => {
                    for (n, line) in code_lines(&b.lang, &b.text).into_iter().enumerate() {
                        if n > 0 {
                            p = p.add_run(Run::new().add_break(BreakType::TextWrapping));
                        }
                        for (frag, f) in line {
                            let mut r = Run::new()
                                .add_text(frag)
                                .fonts(
                                    RunFonts::new()
                                        .ascii(&mono)
                                        .hi_ansi(&mono)
                                        .east_asia(&mono)
                                        .cs(&mono),
                                )
                                .size((size * 2.0).round() as usize);
                            if let Some(c) = f.color {
                                r = r.color(format!("{:02X}{:02X}{:02X}", c[0], c[1], c[2]));
                            }
                            p = p.add_run(r);
                        }
                    }
                }
                _ => {
                    if b.kind.is_list() {
                        let marker = if b.kind == Kind::Ordered {
                            format!("{}. ", 1)
                        } else {
                            "• ".to_string()
                        };
                        p = p.add_run(Run::new().add_text(marker).size((size * 2.0) as usize));
                    }
                    for (t, f) in b.runs() {
                        for r in rich_runs(&t, &f, size, force_bold, default_color) {
                            if f.link != 0 {
                                p = p.add_hyperlink(
                                    Hyperlink::new(
                                        safe_url(doc.link_url(f.link), false),
                                        HyperlinkType::External,
                                    )
                                    .add_run(r),
                                );
                            } else {
                                p = p.add_run(r);
                            }
                        }
                    }
                }
            }
            p
        };
        let hf_table = |b: &Block| -> Option<Table> {
            let tb = b.table.as_ref()?;
            let ncols = tb.cols().max(1);
            let colw = ((tw as i32 - 2 * m) / ncols as i32).max(500) as usize;
            let mut rows = vec![];
            for (ri, row) in tb.rows.iter().enumerate() {
                let mut cells = vec![];
                for c in 0..ncols {
                    let mut p = Paragraph::new().align(match tb.aligns.get(c) {
                        Some(crate::model::Align::Center) => AlignmentType::Center,
                        Some(crate::model::Align::Right) => AlignmentType::Right,
                        _ => AlignmentType::Left,
                    });
                    if let Some(cb) = row.get(c) {
                        for (t, f) in cb.runs() {
                            for r in rich_runs(&t, &f, st.size, ri == 0, None) {
                                p = p.add_run(r);
                            }
                        }
                    }
                    cells.push(TableCell::new().add_paragraph(p));
                }
                rows.push(TableRow::new(cells));
            }
            Some(Table::new(rows).set_grid(vec![colw; ncols]))
        };
        // Imágenes en cabecera/pie: párrafo con la imagen y, si existe, su leyenda.
        let hf_image = |b: &Block| -> Vec<Paragraph> {
            let mut out = vec![];
            let Some(im) = &b.image else {
                return out;
            };
            if !images::is_safe_image_ref(&im.src, img_base) {
                return out;
            }
            let img_path = images::resolve(&im.src, img_base);
            if let Some((png, pw, ph)) = images::to_png_rgb(&img_path) {
                let content_px = (w - 2.0 * st.margin_mm) * 96.0 / 25.4;
                let dw = images::display_w(pw as f32, content_px, im.scale);
                let dh = dw * ph as f32 / pw.max(1) as f32;
                out.push(
                    Paragraph::new()
                        .align(match im.align {
                            Align::Left => AlignmentType::Left,
                            Align::Center => AlignmentType::Center,
                            Align::Right => AlignmentType::Right,
                        })
                        .add_run(Run::new().add_image(
                            Pic::new(&png)
                                .size((dw * 9525.0) as u32, (dh * 9525.0) as u32),
                        )),
                );
                let caption = if !im.caption.is_empty() {
                    im.caption.as_str()
                } else {
                    b.text.as_str()
                };
                if !caption.trim().is_empty() {
                    let mut p = Paragraph::new().align(match im.align {
                        Align::Left => AlignmentType::Left,
                        Align::Center => AlignmentType::Center,
                        Align::Right => AlignmentType::Right,
                    });
                    for (t, f) in Block::from_text(Kind::Para, caption).runs() {
                        for r in rich_runs(
                            &t,
                            &f,
                            st.size * 0.85,
                            false,
                            Some("666666"),
                        ) {
                            p = p.add_run(r);
                        }
                    }
                    out.push(p);
                }
            }
            out
        };
        let mut header = Header::new();
        if doc.has_rich_header() {
            for b in doc.header_blocks() {
                if b.kind == Kind::Table {
                    if let Some(t) = hf_table(b) {
                        header = header.add_table(t);
                    }
                } else if b.kind == Kind::Image {
                    for p in hf_image(b) {
                        header = header.add_paragraph(p);
                    }
                } else {
                    header = header.add_paragraph(hf_para(b));
                }
            }
        } else if has_header {
            header = header.add_paragraph(docx_hf_paragraph(
                &st.header,
                &doc_title,
                &date,
                st.skip_pages,
            ));
        }
        let mut footer = Footer::new();
        if doc.has_rich_footer() {
            for b in doc.footer_blocks() {
                if b.kind == Kind::Table {
                    if let Some(t) = hf_table(b) {
                        footer = footer.add_table(t);
                    }
                } else if b.kind == Kind::Image {
                    for p in hf_image(b) {
                        footer = footer.add_paragraph(p);
                    }
                } else {
                    footer = footer.add_paragraph(hf_para(b));
                }
            }
        } else if has_footer {
            footer = footer.add_paragraph(docx_hf_paragraph(
                &st.footer,
                &doc_title,
                &date,
                st.skip_pages,
            ));
        }
        if st.skip_pages == 1 {
            // Primera página distinta con cabecera/pie vacíos.
            if has_header {
                d = d.first_header(Header::new()).header(header);
            }
            if has_footer {
                d = d.first_footer(Footer::new()).footer(footer);
            }
        } else {
            if has_header {
                d = d.header(header);
            }
            if has_footer {
                d = d.footer(footer);
            }
        }
    }
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    d.build().pack(file).map_err(|e| e.to_string())
}

// ───────────────────────────── PDF ─────────────────────────────

/// Extrae la cara `index` de una colección TrueType (.ttc) como fuente sfnt
/// autónoma.  Si los datos no son una colección, se devuelven tal cual.
///
/// En macOS casi todas las fuentes del sistema (Helvetica, Helvetica Neue,
/// Menlo…) viven en colecciones .ttc con varias caras.  genpdf usa rusttype,
/// que no sabe seleccionar una cara de una colección, así que le entregamos la
/// cara pedida reconstruida como fuente independiente: se copia su directorio
/// de tablas y, tras él, una a una, las tablas que referencia.
///
/// Ojo: en un .ttc los offsets de las tablas del directorio de cada cara son
/// **absolutos** (desde el principio del archivo), no relativos al inicio de
/// la cara; así varias caras pueden compartir una misma tabla.  (Sumar la
/// base de la cara aquí corrompe la fuente: así fallaban los tests en macOS.)
pub(crate) fn extract_face(data: &[u8], index: u32) -> Vec<u8> {
    // Cabecera TTC: «ttcf», versión, numFonts, offsets[].
    if data.len() < 12 || &data[0..4] != b"ttcf" {
        return data.to_vec();
    }
    let word = |i: usize| -> Option<u32> {
        data.get(i..i + 4)
            .map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    };
    let base = match word(12 + 4 * index as usize) {
        Some(b) => b as usize,
        None => return data.to_vec(),
    };
    // Directorio de la cara: sfntVersion, numTables, … y registros de 16 bytes.
    if data.len() < base + 12 {
        return data.to_vec();
    }
    let num_tables = u16::from_be_bytes([data[base + 4], data[base + 5]]) as usize;
    let dir_len = 12 + num_tables * 16;
    if num_tables == 0 || data.len() < base + dir_len {
        return data.to_vec();
    }
    // Reconstruye el sfnt copiando solo las tablas de esta cara (sin duplicar
    // las compartidas entre caras o repetidas en el directorio).
    let mut out = data[base..base + dir_len].to_vec();
    let mut copied: HashMap<usize, u32> = HashMap::new();
    for t in 0..num_tables {
        let rec = 12 + t * 16;
        let off = u32::from_be_bytes(out[rec + 8..rec + 12].try_into().unwrap()) as usize;
        let len = u32::from_be_bytes(out[rec + 12..rec + 16].try_into().unwrap()) as usize;
        let end = match off.checked_add(len) {
            Some(e) if e <= data.len() => e,
            _ => return data.to_vec(), // Colección malformada: usa los datos tal cual.
        };
        let new_off = match copied.get(&off) {
            Some(&o) => o,
            None => {
                while out.len() % 4 != 0 {
                    out.push(0);
                }
                let o = out.len() as u32;
                out.extend_from_slice(&data[off..end]);
                copied.insert(off, o);
                o
            }
        };
        out[rec + 8..rec + 12].copy_from_slice(&new_off.to_be_bytes());
    }
    out
}

/// Comprueba si una fuente tiene glifo para un carácter (para elegir fuentes de respaldo por alfabeto).
struct Coverage<'a> {
    sys: &'a SysFonts,
    data: HashMap<String, Option<(Vec<u8>, u32)>>,
    cache: HashMap<(String, char), bool>,
}

impl<'a> Coverage<'a> {
    fn has(&mut self, family: &str, c: char) -> bool {
        if let Some(v) = self.cache.get(&(family.to_string(), c)) {
            return *v;
        }
        let sys = self.sys;
        let data = self
            .data
            .entry(family.to_string())
            .or_insert_with(|| sys.face(family, false, false).map(|f| (f.data, f.index)));
        let r = data
            .as_ref()
            .and_then(|(d, i)| ttf_parser::Face::parse(d, *i).ok())
            .map(|f| f.glyph_index(c).is_some())
            .unwrap_or(false);
        self.cache.insert((family.to_string(), c), r);
        r
    }
}

/// Posición horizontal de una línea de cabecera/pie en el PDF: usa el mismo
/// margen izquierdo/derecho que el área de texto principal.
pub(crate) fn pdf_hf_line_x(align: Align, text_w: f64, page_w: f64, margin: f64) -> f64 {
    let avail_w = (page_w - 2.0 * margin).max(0.0);
    match align {
        Align::Left => margin,
        Align::Center => margin + ((avail_w - text_w) / 2.0).max(0.0),
        Align::Right => (page_w - margin - text_w).max(margin),
    }
}

/// Líneas de texto de una cabecera/pie para el PDF, con la alineación
/// horizontal de cada bloque (la cadena legada se centra como antes).
fn pdf_hf_lines(
    blocks: &[Block],
    legacy: &str,
    page: usize,
    pages: usize,
    title: &str,
    date: &str,
) -> Vec<(String, Align)> {
    let expand = |text: &str| crate::header_footer::expand(text, page, pages, title, date);
    if blocks.is_empty() {
        expand(legacy)
            .lines()
            .map(|l| (l.to_string(), Align::Center))
            .collect()
    } else {
        let mut out = Vec::new();
        for b in blocks {
            let text = b.plain_text();
            if text.trim().is_empty() {
                continue;
            }
            for line in expand(&text).lines() {
                out.push((line.to_string(), b.align));
            }
        }
        out
    }
}

/// Decorador de página para PDF: aplica márgenes y dibuja cabecera/pie en
/// el espacio de margen, omitiendo las primeras `skip_pages` páginas.
struct PdfHeaderFooter {
    header: String,
    footer: String,
    header_blocks: Vec<Block>,
    footer_blocks: Vec<Block>,
    skip_pages: u32,
    margin_mm: f64,
    title: String,
    date: String,
    total_pages: Option<usize>,
    page: usize,
    seen: std::rc::Rc<std::cell::Cell<usize>>,
}

impl genpdf::PageDecorator for PdfHeaderFooter {
    fn decorate_page<'a>(
        &mut self,
        context: &genpdf::Context,
        mut area: genpdf::render::Area<'a>,
        style: genpdf::style::Style,
    ) -> Result<genpdf::render::Area<'a>, genpdf::error::Error> {
        use genpdf::style::Color;
        use genpdf::Position;
        self.page += 1;
        self.seen.set(self.page);
        let page = self.page;
        if crate::header_footer::visible_on_page(page, self.skip_pages) {
            let full = area.clone();
            let size = full.size();
            let w: f64 = Into::<printpdf::Mm>::into(size.width).0;
            let h: f64 = Into::<printpdf::Mm>::into(size.height).0;
            let mut hf_style = style.clone();
            hf_style.set_font_size(9);
            hf_style.set_color(Color::Rgb(102, 102, 102));
            let edge = (self.margin_mm * 0.35).clamp(2.0, 12.0);
            let line_h = 4.2_f64;
            let pages = self.total_pages.unwrap_or(0);
            let inset = self.margin_mm;
            let draw = |lines: &[(String, Align)], mut y: f64| -> Result<(), genpdf::error::Error> {
                for (line, align) in lines {
                    if !line.is_empty() {
                        let font = hf_style.font(&context.font_cache);
                        let tw: f64 =
                            Into::<printpdf::Mm>::into(font.str_width(&context.font_cache, line, 9)).0;
                        let x = pdf_hf_line_x(*align, tw, w, inset);
                        full.print_str(
                            &context.font_cache,
                            Position::new(x, y),
                            hf_style.clone(),
                            line,
                        )?;
                    }
                    y += line_h;
                }
                Ok(())
            };
            let header_lines = pdf_hf_lines(
                &self.header_blocks,
                &self.header,
                page,
                pages,
                &self.title,
                &self.date,
            );
            if header_lines.iter().any(|(l, _)| !l.trim().is_empty()) {
                draw(&header_lines, edge)?;
            }
            let footer_lines = pdf_hf_lines(
                &self.footer_blocks,
                &self.footer,
                page,
                pages,
                &self.title,
                &self.date,
            );
            if footer_lines.iter().any(|(l, _)| !l.trim().is_empty()) {
                let lines = footer_lines.len().max(1);
                let y = (h - edge - line_h * lines as f64).max(0.0);
                draw(&footer_lines, y)?;
            }
        }
        area.add_margins(genpdf::Margins::all(self.margin_mm));
        Ok(area)
    }
}

pub fn to_pdf(
    doc: &Doc,
    sys: &SysFonts,
    path: &Path,
    img_base: Option<&Path>,
) -> Result<(), String> {
    let needs_pages = doc.has_header_footer() && doc.header_footer_needs_page_count();
    let (mut bytes, count) = render_pdf_once(doc, sys, img_base, None)?;
    if needs_pages && count > 0 {
        if let Ok((bytes2, count2)) = render_pdf_once(doc, sys, img_base, Some(count)) {
            if count2 == count {
                bytes = bytes2;
            }
        }
    }
    std::fs::write(path, &bytes).map_err(|e| e.to_string())?;
    // genpdf no comprime los flujos: lo hacemos nosotros (los PDF pesan ~3x menos).
    if let Ok(mut d) = lopdf::Document::load(path) {
        d.compress();
        let _ = d.save(path);
    }
    Ok(())
}

fn render_pdf_once(
    doc: &Doc,
    sys: &SysFonts,
    img_base: Option<&Path>,
    total_pages: Option<usize>,
) -> Result<(Vec<u8>, usize), String> {
    use genpdf::elements as el;
    use genpdf::fonts::{self, FontData, FontFamily};
    use genpdf::style::{Color, Style};
    use genpdf::{Margins, SimplePageDecorator, Size};

    let st = &doc.settings;
    let base = default_font(doc, Some(sys)).to_string();

    // Carga una familia por estilos, degradando cada estilo fallido a la
    // regular: basta con que la regular sea usable por rusttype/genpdf.
    // (Hay familias cuyo estilo negrita/cursiva es CFF o está en otra cara
    // de un .ttc y no carga; eso no debe invalidar toda la familia.)
    let load_family = |name: &str| -> Option<FontFamily<FontData>> {
        let load_face = |b: bool, i: bool| -> Option<FontData> {
            // En macOS y Windows muchas fuentes son colecciones .ttc con
            // varias caras; extrae la pedida como fuente autónoma porque
            // rusttype (vía genpdf) no admite colecciones.
            let f = sys.face(name, b, i)?;
            let data = extract_face(&f.data, f.index);
            FontData::new(data, None).ok()
        };
        let regular = load_face(false, false)?;
        let style = |b: bool, i: bool| load_face(b, i).unwrap_or_else(|| regular.clone());
        Some(FontFamily {
            regular: regular.clone(),
            bold: style(true, false),
            italic: style(false, true),
            bold_italic: style(true, true),
        })
    };

    // Fuente principal: la del documento, luego la sans/serif/mono del
    // sistema y, en última instancia, cualquier familia instalada que
    // genpdf sepa cargar (en macOS/Windows las preferidas pueden ser
    // colecciones .ttc o CFF que rusttype no admite).
    let (first_name, first) = [base.clone(), sys.sans.clone(), sys.serif.clone(), sys.mono.clone()]
        .into_iter()
        .chain(sys.families.iter().cloned())
        .fold(None, |acc, n| {
            acc.or_else(|| load_family(&n).map(|f| (n, f)))
        })
        .ok_or_else(|| {
            "No se encontró ninguna fuente del sistema para generar el PDF".to_string()
        })?;
    let mut pdf = genpdf::Document::new(first);
    pdf.set_title(title_of(doc));
    let (w, h) = st.page_mm();
    pdf.set_paper_size(Size::new(w as f64, h as f64));
    pdf.set_font_size(st.size.round() as u8);
    pdf.set_line_spacing(1.25);
    let seen = std::rc::Rc::new(std::cell::Cell::new(0usize));
    if doc.has_header_footer() {
        pdf.set_page_decorator(PdfHeaderFooter {
            header: st.header.clone(),
            footer: st.footer.clone(),
            header_blocks: doc.header_blocks().cloned().collect(),
            footer_blocks: doc.footer_blocks().cloned().collect(),
            skip_pages: st.skip_pages,
            margin_mm: st.margin_mm as f64,
            title: title_of(doc),
            date: crate::header_footer::today_iso(),
            total_pages,
            page: 0,
            seen: seen.clone(),
        });
    } else {
        let mut deco = SimplePageDecorator::new();
        deco.set_margins(Margins::all(st.margin_mm as f64));
        pdf.set_page_decorator(deco);
    }

    let fallbacks = sys.fallbacks();
    let mut cov = Coverage {
        sys,
        data: HashMap::new(),
        cache: HashMap::new(),
    };
    let mut handles: HashMap<String, FontFamily<fonts::Font>> = HashMap::new();
    let mut handle = |pdf: &mut genpdf::Document, name: &str| -> Option<FontFamily<fonts::Font>> {
        if let Some(h) = handles.get(name) {
            return Some(*h);
        }
        let fam = load_family(name)?;
        let h = pdf.add_font_family(fam);
        handles.insert(name.to_string(), h);
        Some(h)
    };

    // Divide el texto en segmentos con la fuente adecuada para cada alfabeto.
    let mut build_par = |pdf: &mut genpdf::Document,
                         runs: &[(String, Fmt)],
                         size: f32,
                         force_bold: bool,
                         default_color: Option<Color>,
                         force_font: Option<&str>|
     -> el::Paragraph {
        let mut p = el::Paragraph::default();
        for (text, f) in runs {
            let primary = if let Some(ff) = force_font {
                ff.to_string()
            } else if f.code {
                sys.mono.clone()
            } else if f.font != 0 && sys.has(doc.font_name(f.font)) {
                doc.font_name(f.font).to_string()
            } else {
                base.clone()
            };
            let mut segs: Vec<(String, String)> = vec![];
            for c in text.chars() {
                let fam = if c.is_whitespace() || c.is_ascii() || cov.has(&primary, c) {
                    primary.clone()
                } else {
                    fallbacks
                        .iter()
                        .find(|fb| cov.has(fb, c))
                        .cloned()
                        .unwrap_or_else(|| primary.clone())
                };
                match segs.last_mut() {
                    Some((sf, s)) if *sf == fam || c.is_whitespace() => s.push(c),
                    _ => segs.push((fam, c.to_string())),
                }
            }
            for (fam, s) in segs {
                let mut style = Style::new();
                if fam != first_name {
                    if let Some(hf) = handle(pdf, &fam) {
                        style.set_font_family(hf);
                    }
                }
                let mut pt = if f.size != 0 { f.size as f32 } else { size };
                if f.sup || f.sub {
                    pt *= 0.72;
                }
                if f.math && f.code {
                    pt *= 0.95;
                }
                style.set_font_size(pt.round().clamp(1.0, 250.0) as u8);
                if f.bold || force_bold {
                    style.set_bold();
                }
                if f.italic {
                    style.set_italic();
                }
                if let Some(c) = f.color {
                    style.set_color(Color::Rgb(c[0], c[1], c[2]));
                } else if f.link != 0 {
                    style.set_color(Color::Rgb(5, 99, 193));
                } else if let Some(c) = default_color {
                    style.set_color(c);
                }
                p.push_styled(s, style);
            }
        }
        p
    };

    let split_lines = |b: &Block| -> Vec<Vec<(String, Fmt)>> {
        let mut lines: Vec<Vec<(String, Fmt)>> = vec![vec![]];
        for (t, f) in b.runs() {
            for (i, part) in t.split('\n').enumerate() {
                if i > 0 {
                    lines.push(vec![]);
                }
                if !part.is_empty() {
                    lines.last_mut().unwrap().push((part.to_string(), f));
                }
            }
        }
        lines
    };

    let nums = doc.numbering();
    let caption_nums = if st.numbering {
        doc.caption_numbers()
    } else {
        vec![]
    };
    let (fig_lbl, tab_lbl) = numbering_labels(&st.lang);
    for (i, b) in doc.blocks.iter().enumerate() {
        if b.zone != Zone::Body {
            continue;
        }
        let size = doc.base_size(b);
        let heading = matches!(b.kind, Kind::Heading(_));
        match b.kind {
            Kind::Rule => {
                pdf.push(el::Break::new(0.3));
                let n = (((w - 2.0 * st.margin_mm) / 1.75) as usize).max(10);
                let runs = vec![("_".repeat(n), Fmt::default())];
                let p = build_par(
                    &mut pdf,
                    &runs,
                    9.0,
                    false,
                    Some(Color::Rgb(150, 150, 150)),
                    None,
                );
                pdf.push(p);
                pdf.push(el::Break::new(0.3));
            }
            Kind::Code => {
                let mut lay = el::LinearLayout::vertical();
                for line in code_lines(&b.lang, &b.text) {
                    let runs = if line.is_empty() {
                        vec![(" ".to_string(), Fmt::default())]
                    } else {
                        line
                    };
                    lay.push(build_par(
                        &mut pdf,
                        &runs,
                        size,
                        false,
                        None,
                        Some(&sys.mono),
                    ));
                }
                pdf.push(el::PaddedElement::new(
                    el::FramedElement::new(el::PaddedElement::new(lay, Margins::all(2.0))),
                    Margins::trbl(1.0, 0.0, 3.0, 0.0),
                ));
            }
            Kind::Table => {
                if let Some(tb) = &b.table {
                    // Leyenda de tabla con numeración.
                    if !tb.caption.is_empty() {
                        let num = caption_nums.get(i).map(|(f, t)| *t).unwrap_or(0);
                        let text = if num > 0 {
                            format!("{} {}: {}", tab_lbl, num, tb.caption)
                        } else {
                            tb.caption.clone()
                        };
                        let runs = vec![(
                            text,
                            Fmt {
                                bold: true,
                                ..Default::default()
                            },
                        )];
                        let par = build_par(&mut pdf, &runs, st.size * 0.9, false, None, None);
                        pdf.push(el::PaddedElement::new(
                            par,
                            Margins::trbl(1.0, 0.0, 1.0, 0.0),
                        ));
                    }
                    let ncols = tb.cols().max(1);
                    let mut tbl = el::TableLayout::new(vec![1; ncols]);
                    tbl.set_cell_decorator(el::FrameCellDecorator::new(true, true, false));
                    for (ri, row) in tb.rows.iter().enumerate() {
                        let mut r = tbl.row();
                        for c in 0..ncols {
                            let mut runs: Vec<(String, Fmt)> =
                                row.get(c).map(|cb| cb.runs()).unwrap_or_default();
                            if runs.is_empty() {
                                runs.push((" ".to_string(), Fmt::default()));
                            }
                            let mut par = build_par(&mut pdf, &runs, st.size, ri == 0, None, None);
                            par.set_alignment(match tb.aligns.get(c) {
                                Some(crate::model::Align::Center) => genpdf::Alignment::Center,
                                Some(crate::model::Align::Right) => genpdf::Alignment::Right,
                                _ => genpdf::Alignment::Left,
                            });
                            r = r.element(el::PaddedElement::new(par, Margins::all(1.5)));
                        }
                        r.push().map_err(|e| e.to_string())?;
                    }
                    pdf.push(el::PaddedElement::new(
                        tbl,
                        Margins::trbl(1.0, 0.0, 3.0, 0.0),
                    ));
                }
            }
            Kind::Image => {
                if let Some(im) = &b.image {
                    // Seguridad: ignorar referencias inseguras
                    if !images::is_safe_image_ref(&im.src, img_base) {
                        continue;
                    }
                    let img_path = images::resolve(&im.src, img_base);
                    match images::to_png_rgb(&img_path) {
                        Some((png, pw, _)) => {
                            let content_px = (w - 2.0 * st.margin_mm) * 96.0 / 25.4;
                            let mm = if im.width_mm > 0.0 {
                                (im.width_mm * 25.4 / 96.0) as f64
                            } else {
                                images::display_w(pw as f32, content_px, im.scale) as f64 * 25.4
                                    / 96.0
                            };
                            let dpi = pw as f64 / (mm / 25.4).max(0.1);
                            if let Ok(img) = el::Image::from_reader(std::io::Cursor::new(png)) {
                                pdf.push(el::PaddedElement::new(
                                    img.with_dpi(dpi),
                                    Margins::trbl(1.0, 0.0, 3.0, 0.0),
                                ));
                            }
                        }
                        None => {
                            let runs = vec![(
                                format!("[{}]", im.src),
                                Fmt {
                                    color: Some([180, 60, 60]),
                                    ..Default::default()
                                },
                            )];
                            let par = build_par(&mut pdf, &runs, st.size, false, None, None);
                            pdf.push(par);
                        }
                    }
                }
                // Caption: use caption field or alt field or text
                let caption_text = if let Some(im) = &b.image {
                    if !im.caption.is_empty() {
                        &im.caption
                    } else if !im.alt.is_empty() {
                        &im.alt
                    } else if !b.text.is_empty() {
                        &b.text
                    } else {
                        ""
                    }
                } else {
                    ""
                };
                if !caption_text.is_empty() {
                    let mut text = caption_text.to_string();
                    if st.numbering {
                        let num = caption_nums.get(i).map(|(f, _)| *f).unwrap_or(0);
                        if num > 0 {
                            text = format!("{} {}: {}", fig_lbl, num, text);
                        }
                    }
                    let runs = vec![(
                        text,
                        Fmt {
                            color: Some([100, 100, 100]),
                            ..Default::default()
                        },
                    )];
                    let par = build_par(
                        &mut pdf,
                        &runs,
                        st.size * 0.85,
                        false,
                        None,
                        Some(&sys.mono),
                    );
                    pdf.push(el::PaddedElement::new(
                        par,
                        Margins::trbl(0.0, 0.0, 3.0, 0.0),
                    ));
                }
            }
            Kind::Bullet | Kind::Ordered => {
                let marker = if b.kind == Kind::Ordered {
                    format!("{}.", nums[i])
                } else {
                    "•".to_string()
                };
                let mut tbl = el::TableLayout::new(vec![1, 24]);
                for (n, line) in split_lines(b).into_iter().enumerate() {
                    let mrun = vec![(
                        if n == 0 {
                            marker.clone()
                        } else {
                            " ".to_string()
                        },
                        Fmt::default(),
                    )];
                    let mp = build_par(&mut pdf, &mrun, size, false, None, None);
                    let mut cp = build_par(&mut pdf, &line, size, false, None, None);
                    cp.set_alignment(match b.align {
                        crate::model::Align::Left => genpdf::Alignment::Left,
                        crate::model::Align::Center => genpdf::Alignment::Center,
                        crate::model::Align::Right => genpdf::Alignment::Right,
                    });
                    tbl.row()
                        .element(mp)
                        .element(cp)
                        .push()
                        .map_err(|e| e.to_string())?;
                }
                let list_extra = b.indent as f64 * st.size as f64 * 0.3528;
                let list_bottom = 1.5 + b.space_after as f64 * 25.4 / 72.0;
                pdf.push(el::PaddedElement::new(
                    tbl,
                    Margins::trbl(
                        0.0,
                        0.0,
                        list_bottom,
                        5.0 * (b.level as f64 + 1.0) + list_extra,
                    ),
                ));
            }
            _ => {
                let lines = split_lines(b);
                let color = if b.kind == Kind::Quote {
                    Some(Color::Rgb(85, 85, 85))
                } else {
                    None
                };
                let (top, bottom0, left0) = match b.kind {
                    Kind::Heading(_) => (3.0, 2.0, 0.0),
                    Kind::Quote => (0.0, 2.5, 8.0),
                    _ => (0.0, 2.5, 0.0),
                };
                let indent_mm = b.indent as f64 * st.size as f64 * 0.3528;
                let bottom = bottom0 + b.space_after as f64 * 25.4 / 72.0;
                let align = match b.align {
                    crate::model::Align::Left => genpdf::Alignment::Left,
                    crate::model::Align::Center => genpdf::Alignment::Center,
                    crate::model::Align::Right => genpdf::Alignment::Right,
                };
                let mut lay = el::LinearLayout::vertical();
                for line in &lines {
                    if line.is_empty() {
                        lay.push(el::Break::new(1.0));
                    } else {
                        let mut par = build_par(&mut pdf, line, size, heading, color, None);
                        par.set_alignment(align);
                        lay.push(par);
                    }
                }
                pdf.push(el::PaddedElement::new(
                    lay,
                    Margins::trbl(top, 0.0, bottom, left0 + indent_mm),
                ));
            }
        }
    }
    let mut buf = Vec::new();
    pdf.render(&mut buf).map_err(|e| e.to_string())?;
    Ok((buf, seen.get()))
}

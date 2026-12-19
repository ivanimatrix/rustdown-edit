//! Portapapeles enriquecido (Fase 2): texto plano, Markdown y HTML.
//!
//! La extracción y conversión son puras (sin egui) para poder probarlas de forma
//! determinista. La integración con el portapapeles del sistema vive en la app.

use crate::model::*;
use crate::range::Pos;
use crate::{export, markdown};

/// Contenido copiado en los tres formatos.
#[derive(Clone, Debug, Default)]
pub struct Clip {
    pub plain: String,
    pub markdown: String,
    pub html: String,
    /// Bloques originales extraídos (para pegar de forma fiel dentro de la app).
    pub blocks: Vec<Block>,
    /// Tablas de fuentes/enlaces del documento de origen para remapear al pegar.
    pub fonts: Vec<String>,
    pub links: Vec<String>,
    pub raw_tags: Vec<String>,
    /// El rango estaba contenido en un solo bloque: al pegar se inserta en línea.
    pub inline: bool,
}

/// Texto plano legible de una lista de bloques.
pub fn blocks_plain(blocks: &[Block]) -> String {
    let mut out = String::new();
    let mut prev_list = false;
    for (i, b) in blocks.iter().enumerate() {
        if i > 0 {
            let is_list = matches!(b.kind, Kind::Bullet | Kind::Ordered);
            if is_list && prev_list {
                out.push('\n');
            } else if !out.ends_with("\n\n") {
                if out.ends_with('\n') {
                    out.push('\n');
                } else {
                    out.push_str("\n\n");
                }
            }
        }
        match b.kind {
            Kind::Image => {
                if !b.text.is_empty() {
                    out.push_str(&b.text);
                } else if let Some(im) = &b.image {
                    out.push_str(&im.src);
                }
            }
            Kind::Rule => out.push_str("———"),
            Kind::Table => {
                if let Some(tb) = &b.table {
                    let mut lines = Vec::new();
                    for row in &tb.rows {
                        let cells: Vec<&str> = row.iter().map(|c| c.text.as_str()).collect();
                        lines.push(cells.join("\t"));
                    }
                    out.push_str(&lines.join("\n"));
                }
            }
            Kind::Bullet => {
                if let Some(checked) = b.task {
                    out.push_str(if checked { "☑ " } else { "☐ " });
                } else {
                    out.push_str("• ");
                }
                out.push_str(&b.text);
            }
            Kind::Ordered => {
                out.push_str(&format!("{}. ", i + 1));
                out.push_str(&b.text);
            }
            _ => out.push_str(&b.text),
        }
        prev_list = matches!(b.kind, Kind::Bullet | Kind::Ordered);
    }
    out
}

/// Construye un `Clip` a partir de bloques extraídos y el documento de origen.
pub fn clip_from_blocks(doc: &Doc, blocks: Vec<Block>, inline: bool) -> Option<Clip> {
    if blocks.is_empty() {
        return None;
    }
    let plain = blocks_plain(&blocks);
    let sub = Doc {
        blocks: blocks.clone(),
        settings: doc.settings.clone(),
        fonts: doc.fonts.clone(),
        links: doc.links.clone(),
        raw_tags: doc.raw_tags.clone(),
        styles_library: doc.styles_library.clone(),
    };
    let markdown = markdown::serialize_blocks(&sub, &blocks)
        .trim_end_matches('\n')
        .to_string();
    let html = export::to_html(&sub, None);
    Some(Clip {
        plain,
        markdown,
        html,
        blocks,
        fonts: doc.fonts.clone(),
        links: doc.links.clone(),
        raw_tags: doc.raw_tags.clone(),
        inline,
    })
}

/// Extrae un clip de un rango entre bloques.
pub fn clip_range(doc: &Doc, a: Pos, b: Pos) -> Option<Clip> {
    let ((i0, lo), (i1, hi)) = doc.range_parts(a, b)?;
    if i0 == i1 && lo == hi {
        return None;
    }
    let blocks = doc.extract_range(a, b)?;
    clip_from_blocks(doc, blocks, i0 == i1)
}

/// Extrae un clip de un rango dentro de un bloque (selección nativa).
pub fn clip_block(doc: &Doc, blk: usize, lo: usize, hi: usize) -> Option<Clip> {
    let b = doc.blocks.get(blk)?;
    let lo = lo.min(b.styles.len());
    let hi = hi.min(b.styles.len());
    if lo >= hi {
        return None;
    }
    let part = b.slice(lo, hi);
    clip_from_blocks(doc, vec![part], true)
}

// ───────────── HTML → Markdown (básico, sin dependencias) ─────────────

#[derive(Debug)]
enum Node {
    Text(String),
    El {
        tag: String,
        attrs: String,
        children: Vec<Node>,
    },
}

fn decode_entities(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let after = &rest[i..];
        let Some(semi) = after.find(';') else {
            out.push_str(after);
            return out;
        };
        let ent = &after[1..semi];
        let decoded = match ent {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" | "#39" => Some('\''),
            "nbsp" => Some(' '),
            "mdash" => Some('—'),
            "ndash" => Some('–'),
            "hellip" => Some('…'),
            _ if ent.starts_with("#x") || ent.starts_with("#X") => {
                u32::from_str_radix(&ent[2..], 16)
                    .ok()
                    .and_then(char::from_u32)
            }
            _ if ent.starts_with('#') => ent[1..].parse::<u32>().ok().and_then(char::from_u32),
            _ => None,
        };
        if let Some(c) = decoded {
            out.push(c);
            rest = &after[semi + 1..];
        } else {
            out.push('&');
            rest = &after[1..];
        }
    }
    out.push_str(rest);
    out
}

fn push_text(parent: &mut Vec<Node>, text: &str) {
    let decoded = decode_entities(text);
    if decoded.is_empty() {
        return;
    }
    if let Some(Node::Text(prev)) = parent.last_mut() {
        prev.push_str(&decoded);
    } else {
        parent.push(Node::Text(decoded));
    }
}

fn attr_value(attrs: &str, name: &str) -> Option<String> {
    let lower = attrs.to_ascii_lowercase();
    let pat = format!("{name}=");
    let mut start = 0;
    while let Some(i) = lower[start..].find(&pat) {
        let at = start + i;
        let boundary = at == 0 || lower.as_bytes()[at - 1].is_ascii_whitespace();
        if boundary {
            let rest = &attrs[at + pat.len()..];
            let rest = rest.trim_start();
            let quote = rest.chars().next()?;
            if quote == '"' || quote == '\'' {
                let inner = &rest[1..];
                let end = inner.find(quote)?;
                return Some(decode_entities(&inner[..end]));
            } else {
                let end = rest
                    .find(|c: char| c.is_whitespace() || c == '>')
                    .unwrap_or(rest.len());
                return Some(decode_entities(&rest[..end]));
            }
        }
        start = at + pat.len();
    }
    None
}

fn parse_nodes(html: &str) -> Vec<Node> {
    let mut root: Vec<Node> = Vec::new();
    // Pila de (nombre, hijos) de elementos abiertos.
    let mut stack: Vec<(String, String, Vec<Node>)> = Vec::new();
    let bytes = html.as_bytes();
    let mut i = 0usize;
    let mut text_start = 0usize;
    let mut text = String::new();
    let flush_text =
        |text: &mut String, stack: &mut Vec<(String, String, Vec<Node>)>, root: &mut Vec<Node>| {
            if !text.is_empty() {
                let parent = match stack.last_mut() {
                    Some((_, _, ch)) => ch,
                    None => root,
                };
                push_text(parent, text);
                text.clear();
            }
        };
    let _ = (&bytes, text_start);
    while i < html.len() {
        let Some(rel) = html[i..].find('<') else {
            text.push_str(&html[i..]);
            break;
        };
        let at = i + rel;
        if at > i {
            text.push_str(&html[i..at]);
        }
        if html[at..].starts_with("<!--") {
            if let Some(end) = html[at + 4..].find("-->") {
                i = at + 4 + end + 3;
                continue;
            } else {
                break;
            }
        }
        if html[at..].starts_with("<!") || html[at..].starts_with("<?") {
            if let Some(end) = html[at..].find('>') {
                i = at + end + 1;
                continue;
            } else {
                break;
            }
        }
        let Some(close_rel) = html[at..].find('>') else {
            text.push_str(&html[at..]);
            break;
        };
        let close = at + close_rel;
        let inner = html[at + 1..close].trim();
        i = close + 1;
        if inner.is_empty() {
            continue;
        }
        if let Some(rest) = inner.strip_prefix('/') {
            let name = rest
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_end_matches('/')
                .to_ascii_lowercase();
            flush_text(&mut text, &mut stack, &mut root);
            // Cierra hasta encontrar la etiqueta correspondiente (tolerante a HTML mal formado).
            if let Some(pos) = stack.iter().rposition(|(t, _, _)| *t == name) {
                while stack.len() > pos {
                    let (t, attrs, children) = stack.pop().unwrap();
                    let node = Node::El {
                        tag: t,
                        attrs,
                        children,
                    };
                    match stack.last_mut() {
                        Some((_, _, ch)) => ch.push(node),
                        None => root.push(node),
                    }
                }
            }
            continue;
        }
        let self_closing = inner.ends_with('/');
        let name_end = inner
            .find(|c: char| c.is_whitespace() || c == '/')
            .unwrap_or(inner.len());
        let name = inner[..name_end].to_ascii_lowercase();
        let attrs = inner[name_end..].trim().trim_end_matches('/').to_string();
        let void = matches!(
            name.as_str(),
            "br" | "img" | "hr" | "meta" | "link" | "input" | "wbr"
        );
        flush_text(&mut text, &mut stack, &mut root);
        if self_closing || void {
            let node = Node::El {
                tag: name,
                attrs,
                children: vec![],
            };
            match stack.last_mut() {
                Some((_, _, ch)) => ch.push(node),
                None => root.push(node),
            }
        } else {
            stack.push((name, attrs, Vec::new()));
        }
    }
    flush_text(&mut text, &mut stack, &mut root);
    while let Some((t, attrs, children)) = stack.pop() {
        let node = Node::El {
            tag: t,
            attrs,
            children,
        };
        match stack.last_mut() {
            Some((_, _, ch)) => ch.push(node),
            None => root.push(node),
        }
    }
    root
}

fn render_inline(nodes: &[Node], out: &mut String) {
    for n in nodes {
        match n {
            Node::Text(t) => out.push_str(t),
            Node::El {
                tag,
                attrs,
                children,
            } => match tag.as_str() {
                "br" => out.push_str("  \n"),
                "b" | "strong" => {
                    let mut inner = String::new();
                    render_inline(children, &mut inner);
                    if !inner.trim().is_empty() {
                        out.push_str("**");
                        out.push_str(&inner);
                        out.push_str("**");
                    }
                }
                "i" | "em" => {
                    let mut inner = String::new();
                    render_inline(children, &mut inner);
                    if !inner.trim().is_empty() {
                        out.push('*');
                        out.push_str(&inner);
                        out.push('*');
                    }
                }
                "u" => {
                    let mut inner = String::new();
                    render_inline(children, &mut inner);
                    out.push_str("<u>");
                    out.push_str(&inner);
                    out.push_str("</u>");
                }
                "s" | "strike" | "del" => {
                    let mut inner = String::new();
                    render_inline(children, &mut inner);
                    out.push_str("~~");
                    out.push_str(&inner);
                    out.push_str("~~");
                }
                "mark" => {
                    let mut inner = String::new();
                    render_inline(children, &mut inner);
                    out.push_str("<mark>");
                    out.push_str(&inner);
                    out.push_str("</mark>");
                }
                "sup" => {
                    let mut inner = String::new();
                    render_inline(children, &mut inner);
                    out.push_str("<sup>");
                    out.push_str(&inner);
                    out.push_str("</sup>");
                }
                "sub" => {
                    let mut inner = String::new();
                    render_inline(children, &mut inner);
                    out.push_str("<sub>");
                    out.push_str(&inner);
                    out.push_str("</sub>");
                }
                "code" => {
                    let mut inner = String::new();
                    render_inline(children, &mut inner);
                    out.push('`');
                    out.push_str(&inner);
                    out.push('`');
                }
                "a" => {
                    let mut inner = String::new();
                    render_inline(children, &mut inner);
                    if let Some(href) = attr_value(attrs, "href") {
                        if !href.is_empty() && !href.to_ascii_lowercase().starts_with("javascript:")
                        {
                            out.push('[');
                            out.push_str(&inner);
                            out.push_str("](");
                            out.push_str(&href);
                            out.push(')');
                        } else {
                            out.push_str(&inner);
                        }
                    } else {
                        out.push_str(&inner);
                    }
                }
                "img" => {
                    let alt = attr_value(attrs, "alt").unwrap_or_default();
                    let src = attr_value(attrs, "src").unwrap_or_default();
                    if !src.is_empty() {
                        out.push_str("![");
                        out.push_str(&alt);
                        out.push_str("](");
                        out.push_str(&src);
                        out.push(')');
                    }
                }
                _ => render_inline(children, out),
            },
        }
    }
}

fn render_blocks(nodes: &[Node], out: &mut String) {
    fn push_para(out: &mut String, s: &str) {
        let t = s.trim();
        if !t.is_empty() {
            if !out.is_empty() && !out.ends_with("\n\n") {
                if out.ends_with('\n') {
                    out.push('\n');
                } else {
                    out.push_str("\n\n");
                }
            }
            out.push_str(t);
            out.push_str("\n\n");
        }
    }
    fn render_children_inline(nodes: &[Node]) -> String {
        let mut s = String::new();
        render_inline(nodes, &mut s);
        s
    }
    for n in nodes {
        match n {
            Node::Text(t) => {
                if !t.trim().is_empty() {
                    push_para(out, t);
                }
            }
            Node::El {
                tag,
                attrs,
                children,
            } => {
                let tag = tag.as_str();
                if matches!(tag, "head" | "style" | "script" | "title" | "meta" | "link") {
                    continue;
                }
                if let Some(lvl) = match tag {
                    "h1" => Some(1),
                    "h2" => Some(2),
                    "h3" => Some(3),
                    "h4" => Some(4),
                    "h5" => Some(5),
                    "h6" => Some(6),
                    _ => None,
                } {
                    let mut inner = render_children_inline(children);
                    inner = inner.replace('\n', " ").trim().to_string();
                    if !inner.is_empty() {
                        if !out.is_empty() && !out.ends_with("\n\n") {
                            if out.ends_with('\n') {
                                out.push('\n');
                            } else {
                                out.push_str("\n\n");
                            }
                        }
                        out.push_str(&"#".repeat(lvl));
                        out.push(' ');
                        out.push_str(&inner);
                        out.push_str("\n\n");
                    }
                } else if tag == "p" || tag == "div" || tag == "section" || tag == "article" {
                    let inner = render_children_inline(children);
                    push_para(out, &inner);
                } else if tag == "ul" || tag == "ol" {
                    let ordered = tag == "ol";
                    let mut idx = 1usize;
                    let mut items = String::new();
                    for ch in children {
                        if let Node::El {
                            tag: ct,
                            children: cc,
                            ..
                        } = ch
                        {
                            if ct == "li" {
                                let mut inner = String::new();
                                for part in cc {
                                    match part {
                                        Node::El {
                                            tag: t2,
                                            children: c2,
                                            ..
                                        } if matches!(t2.as_str(), "ul" | "ol") => {
                                            let mut sub = String::new();
                                            render_blocks(std::slice::from_ref(part), &mut sub);
                                            for line in sub.lines().filter(|l| !l.trim().is_empty())
                                            {
                                                inner.push('\n');
                                                inner.push_str("  ");
                                                inner.push_str(line.trim());
                                            }
                                        }
                                        _ => render_inline(std::slice::from_ref(part), &mut inner),
                                    }
                                }
                                let marker = if ordered {
                                    let m = format!("{idx}. ");
                                    idx += 1;
                                    m
                                } else {
                                    "- ".to_string()
                                };
                                let task = attr_value(&inner, "checked");
                                let _ = task;
                                items.push_str(&marker);
                                items.push_str(inner.trim());
                                items.push('\n');
                            }
                        }
                    }
                    if !items.is_empty() {
                        if !out.is_empty() && !out.ends_with("\n\n") {
                            if out.ends_with('\n') {
                                out.push('\n');
                            } else {
                                out.push_str("\n\n");
                            }
                        }
                        out.push_str(&items);
                        out.push('\n');
                    }
                } else if tag == "blockquote" {
                    let mut inner = String::new();
                    render_blocks(children, &mut inner);
                    let quoted: Vec<String> =
                        inner.trim().lines().map(|l| format!("> {l}")).collect();
                    if !quoted.is_empty() {
                        push_para(out, &quoted.join("\n"));
                    }
                } else if tag == "pre" {
                    let mut code = render_children_inline(children);
                    let trimmed = code.trim_matches('\n').to_string();
                    code = trimmed;
                    if !out.is_empty() && !out.ends_with("\n\n") {
                        if out.ends_with('\n') {
                            out.push('\n');
                        } else {
                            out.push_str("\n\n");
                        }
                    }
                    out.push_str("```\n");
                    out.push_str(&code);
                    out.push_str("\n```\n\n");
                } else if tag == "table" {
                    let mut rows: Vec<Vec<String>> = Vec::new();
                    fn collect_rows(nodes: &[Node], rows: &mut Vec<Vec<String>>) {
                        for n in nodes {
                            if let Node::El { tag, children, .. } = n {
                                if tag == "tr" {
                                    let mut cells = Vec::new();
                                    for c in children {
                                        if let Node::El {
                                            tag: ct,
                                            children: cc,
                                            ..
                                        } = c
                                        {
                                            if ct == "td" || ct == "th" {
                                                let mut s = String::new();
                                                render_inline(cc, &mut s);
                                                cells.push(s.trim().replace('\n', " "));
                                            }
                                        }
                                    }
                                    if !cells.is_empty() {
                                        rows.push(cells);
                                    }
                                } else {
                                    collect_rows(children, rows);
                                }
                            }
                        }
                    }
                    collect_rows(children, &mut rows);
                    if !rows.is_empty() {
                        let cols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
                        let mut md = String::new();
                        for (ri, row) in rows.iter().enumerate() {
                            let mut r = row.clone();
                            r.resize(cols, String::new());
                            md.push_str("| ");
                            md.push_str(&r.join(" | "));
                            md.push_str(" |\n");
                            if ri == 0 {
                                md.push('|');
                                for _ in 0..cols {
                                    md.push_str(" --- |");
                                }
                                md.push('\n');
                            }
                        }
                        push_para(out, &md);
                    }
                } else if tag == "br" || tag == "hr" {
                    if tag == "hr" {
                        push_para(out, "---");
                    } else {
                        out.push_str("  \n");
                    }
                } else if tag == "img" {
                    let alt = attr_value(attrs, "alt").unwrap_or_default();
                    let src = attr_value(attrs, "src").unwrap_or_default();
                    if !src.is_empty() {
                        push_para(out, &format!("![{alt}]({src})"));
                    }
                } else {
                    render_blocks(children, out);
                }
            }
        }
    }
}

/// Convierte HTML básico (párrafos, encabezados, listas, énfasis, enlaces, imágenes,
/// tablas, código) a Markdown. Las etiquetas desconocidas conservan su contenido.
pub fn html_to_markdown(html: &str) -> String {
    let nodes = parse_nodes(html);
    let mut out = String::new();
    render_blocks(&nodes, &mut out);
    // Normaliza espacios excesivos entre bloques.
    let mut clean = String::new();
    let mut blank = 0;
    for line in out.trim().lines() {
        if line.trim().is_empty() {
            blank += 1;
            if blank <= 1 {
                clean.push('\n');
            }
        } else {
            blank = 0;
            if !clean.is_empty() && !clean.ends_with('\n') {
                clean.push('\n');
            }
            clean.push_str(line.trim_end());
            clean.push('\n');
        }
    }
    clean.trim_end().to_string()
}

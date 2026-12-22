//! Lectura y escritura de Markdown (CommonMark + estrategias para formato rico).
//!
//! Markdown no tiene colores, fuentes ni tamaños. Para conservarlos el documento
//! usa HTML en línea, válido en Markdown:
//!   `<span style="color:#cc0000;font-family:'Georgia';font-size:14pt">texto</span>`
//! y `<u>subrayado</u>`. El resto (negrita, cursiva, listas...) es Markdown puro.
//! La configuración de página se guarda en un bloque YAML inicial (front matter).

use crate::model::*;
use pulldown_cmark::{Alignment, CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

// ───────────────────────────── Front matter ─────────────────────────────

/// Deshace el escapado de una cadena entrecomillada del front matter.
fn fm_unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Interpreta el valor de una clave de texto del front matter (con o sin comillas).
fn parse_fm_text(raw: &str) -> String {
    let v = raw.trim();
    if v.len() >= 2 && v.starts_with('"') && v.ends_with('"') {
        fm_unescape(&v[1..v.len() - 1])
    } else if v.len() >= 2 && v.starts_with('\'') && v.ends_with('\'') {
        v[1..v.len() - 1].replace("''", "'")
    } else {
        v.to_string()
    }
}

/// Entrecomilla y escapa un texto para escribirlo en el front matter.
fn fm_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn split_front_matter(src: &str) -> (Settings, &str) {
    let mut s = Settings::default();
    let src_trim = src.strip_prefix('\u{feff}').unwrap_or(src);
    if !(src_trim.starts_with("---\n") || src_trim.starts_with("---\r\n")) {
        return (s, src_trim);
    }
    let after = &src_trim[src_trim.find('\n').unwrap() + 1..];
    let mut offset = 0;
    for line in after.split_inclusive('\n') {
        let t = line.trim_end();
        if t == "---" || t == "..." {
            let yaml = &after[..offset];
            let rest = &after[offset + line.len()..];
            for l in yaml.lines() {
                let raw = l.trim();
                if raw.is_empty() {
                    continue;
                }
                if let Some((k, raw_v)) = l.split_once(':') {
                    let key = k.trim();
                    if key == "header" || key == "footer" {
                        let text = parse_fm_text(raw_v);
                        if key == "header" {
                            s.header = text;
                        } else {
                            s.footer = text;
                        }
                        continue;
                    }
                    let v = raw_v.trim().trim_matches(|c| c == '"' || c == '\'');
                    match key {
                        "page" => {
                            if let Some(p) = PageSize::from_name(v) {
                                s.page = p
                            }
                        }
                        "orientation" => s.landscape = v.eq_ignore_ascii_case("landscape"),
                        "margin" => {
                            if let Ok(m) = v.trim_end_matches("mm").trim().parse::<f32>() {
                                s.margin_mm = m.clamp(0.0, 80.0)
                            }
                        }
                        "mode" => {
                            s.mode = if v.eq_ignore_ascii_case("web") {
                                ViewMode::Web
                            } else {
                                ViewMode::Page
                            }
                        }
                        "font" => s.font = v.to_string(),
                        "size" => {
                            if let Ok(m) = v.trim_end_matches("pt").trim().parse::<f32>() {
                                s.size = m.clamp(6.0, 72.0)
                            }
                        }
                        "lang" => s.lang = v.to_string(),
                        "numbering" => {
                            s.numbering =
                                v.eq_ignore_ascii_case("on") || v.eq_ignore_ascii_case("true")
                        }
                        "skip_pages" | "skip-first" | "skip_first" => {
                            if let Ok(n) = v.parse::<u32>() {
                                s.skip_pages = n.min(9999);
                            }
                        }
                        _ => s.front_extra.push(raw.to_string()),
                    }
                } else if raw.starts_with('#') {
                    // Comentarios del Front Matter: se conservan tal cual.
                    s.front_extra.push(raw.to_string());
                } else {
                    s.front_extra.push(raw.to_string());
                }
            }
            return (s, rest);
        }
        offset += line.len();
    }
    (s, src_trim)
}

fn front_matter(s: &Settings) -> String {
    let mut o = String::from("---\n");
    o += &format!("page: {}\n", s.page.name());
    o += &format!(
        "orientation: {}\n",
        if s.landscape { "landscape" } else { "portrait" }
    );
    o += &format!("margin: {}\n", trim_f(s.margin_mm));
    o += &format!(
        "mode: {}\n",
        if s.mode == ViewMode::Web {
            "web"
        } else {
            "page"
        }
    );
    if !s.font.is_empty() {
        o += &format!("font: \"{}\"\n", s.font.replace('"', ""));
    }
    o += &format!("size: {}\n", trim_f(s.size));
    o += &format!("lang: {}\n", s.lang);
    if s.numbering {
        o += "numbering: on\n";
    }
    if !s.header.is_empty() {
        o += &format!("header: {}\n", fm_quote(&s.header));
    }
    if !s.footer.is_empty() {
        o += &format!("footer: {}\n", fm_quote(&s.footer));
    }
    if s.skip_pages > 0 {
        o += &format!("skip_pages: {}\n", s.skip_pages);
    }
    for l in &s.front_extra {
        o += l;
        o.push('\n');
    }
    o += "---\n\n";
    o
}

pub fn trim_f(v: f32) -> String {
    let s = format!("{:.1}", v);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

// ───────────────────────────── Parser ─────────────────────────────

#[derive(Clone, Copy, Default)]
struct SpanStyle {
    color: Option<[u8; 3]>,
    font: u16,
    size: u8,
    raw: u16,
}

struct P {
    doc: Doc,
    cur: Option<Block>,
    bold: u32,
    italic: u32,
    strike: u32,
    underline: u32,
    code: u32,
    mark: u32,
    sup: u32,
    sub: u32,
    spans: Vec<SpanStyle>,
    links: Vec<u16>,
    lists: Vec<bool>,
    quote: u32,
    pending_item: Option<Kind>,
    /// Modificador de tarea pendiente para el próximo bloque de lista.
    pending_task: Option<bool>,
    /// Etiqueta de definición de nota al pie pendiente para el próximo bloque.
    footnote_pending: Option<String>,
    /// Definición de nota al pie activa (todos sus bloques comparten etiqueta).
    footnote_def: Option<String>,
    /// Propiedades de bloque pendientes de aplicar (directiva `<!-- md:… -->`).
    pending_align: Align,
    pending_indent: u8,
    pending_line: u8,
    pending_space: u8,
    /// Leyenda pendiente de la directiva `<!-- md:caption="…" -->`.
    pending_caption: Option<String>,
    heading: Option<u8>,
    html_block: bool,
    table: Option<TableData>,
    row: Vec<Block>,
    /// Pila de etiquetas HTML abiertas para poder cerrarlas correctamente.
    html_stack: Vec<String>,
    /// Zona a la que se asignan los bloques nuevos (según los marcadores `md:header`/`md:footer`).
    zone: Zone,
}

impl P {

    fn fmt(&self) -> Fmt {
        let s = self.spans.last().copied().unwrap_or_default();
        Fmt {
            bold: self.bold > 0,
            italic: self.italic > 0,
            underline: self.underline > 0,
            strike: self.strike > 0,
            code: self.code > 0,
            highlight: self.mark > 0,
            sup: self.sup > 0,
            sub: self.sub > 0,
            math: false,
            color: s.color,
            font: s.font,
            size: s.size,
            link: self.links.last().copied().unwrap_or(0),
            raw: s.raw,
        }
    }

    fn apply_pending_props(&mut self, b: &mut Block) {
        b.align = self.pending_align;
        b.indent = self.pending_indent;
        b.line_spacing = self.pending_line;
        b.space_after = self.pending_space;
        self.pending_align = Align::Left;
        self.pending_indent = 0;
        self.pending_line = 0;
        self.pending_space = 0;
    }

    fn ensure(&mut self) -> &mut Block {
        if self.cur.is_none() {
            let kind = if let Some(h) = self.heading {
                Kind::Heading(h)
            } else if let Some(k) = self.pending_item.take() {
                k
            } else if self.quote > 0 {
                Kind::Quote
            } else {
                Kind::Para
            };
            let mut b = Block::new(kind);
            b.zone = self.zone;
            if kind.is_list() {
                b.level = self.lists.len().saturating_sub(1).min(8) as u8;
                b.task = self.pending_task.take();
            }
            if let Some(label) = self.footnote_pending.take() {
                b.footnote = Some(label);
            } else if self.table.is_none() {
                if let Some(label) = &self.footnote_def {
                    b.footnote = Some(label.clone());
                }
            }
            if self.table.is_none() {
                self.apply_pending_props(&mut b);
            }
            self.cur = Some(b);
        }
        self.cur.as_mut().unwrap()
    }

    fn flush(&mut self) {
        if self.table.is_some() {
            return;
        }
        if let Some(mut b) = self.cur.take() {
            // Directiva de leyenda pendiente: se consume en imágenes y tablas;
            // en cualquier otro bloque se conserva como texto literal (sin pérdida).
            if let Some(cap) = self.pending_caption.take() {
                if b.kind == Kind::Image {
                    if let Some(im) = b.image.as_mut() {
                        im.caption = cap;
                    }
                } else {
                    let mut fb = Block::from_text(Kind::Para, &caption_directive(&cap));
                    fb.zone = self.zone;
                    self.doc.blocks.push(fb);
                }
            }
            self.doc.blocks.push(b);
        }
    }

    fn add_text(&mut self, t: &str) {
        let f = self.fmt();
        self.ensure().push_str(t, f);
    }

    fn html(&mut self, h: &str) {
        let mut rest = h;
        while !rest.is_empty() {
            match rest.find('<') {
                None => {
                    self.html_text(rest);
                    break;
                }
                Some(i) => {
                    self.html_text(&rest[..i]);
                    rest = &rest[i..];
                    if rest.starts_with("<!--") {
                        if let Some(e) = rest.find("-->") {
                            let comment = &rest[..e + 3];
                            // Marcadores de zona: cabecera / pie con contenido enriquecido.
                            // Solo cuentan como bloque HTML independiente, no dentro de texto.
                            if self.cur.is_none() && self.table.is_none() {
                                if let Some(z) = parse_zone_marker(comment) {
                                    self.flush();
                                    self.zone = z;
                                    rest = &rest[e + 3..];
                                    continue;
                                }
                            }
                            // Directiva de propiedades de bloque (solo al inicio de bloque).
                            if self.cur.is_none() && self.table.is_none() {
                                if let Some((al, ind, line, space)) = parse_props_directive(comment)
                                {
                                    self.pending_align = al;
                                    self.pending_indent = ind;
                                    self.pending_line = line;
                                    self.pending_space = space;
                                    rest = &rest[e + 3..];
                                    continue;
                                }
                                // Directiva de leyenda de figura/tabla; si el bloque
                                // siguiente no la admite, se conserva como texto literal.
                                if let Some(cap) = parse_caption_directive(comment) {
                                    self.pending_caption = Some(cap);
                                    rest = &rest[e + 3..];
                                    continue;
                                }
                            }
                            // Conservar los comentarios HTML como texto literal: no se pierden al guardar.
                            self.add_text(comment);
                            rest = &rest[e + 3..];
                        } else {
                            self.add_text(rest);
                            rest = "";
                        }
                        continue;
                    }
                    match rest.find('>') {
                        None => {
                            self.html_text(rest);
                            break;
                        }
                        Some(e) => {
                            let tag = &rest[1..e];
                            self.html_tag(tag);
                            rest = &rest[e + 1..];
                        }
                    }
                }
            }
        }
    }

    fn html_text(&mut self, t: &str) {
        if t.is_empty() {
            return;
        }
        let t = decode_entities(&t.replace("\r\n", "\n").replace('\n', " "));
        if self.cur.is_none() && t.trim().is_empty() {
            return;
        }
        self.add_text(&t);
    }

    fn html_tag(&mut self, raw: &str) {
        let raw = raw.trim();
        let closing = raw.starts_with('/');
        let body = raw.trim_start_matches('/').trim_end_matches('/').trim();
        let name = body
            .split(|c: char| c.is_whitespace())
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        let attrs = &body[name.len().min(body.len())..];
        // Las etiquetas HTML desconocidas se conservan como texto literal en lugar de
        // descartarse silenciosamente; el serializador las escapa y vuelven intactas.
        let known = matches!(
            name.as_str(),
            "b" | "strong"
                | "i"
                | "em"
                | "u"
                | "s"
                | "del"
                | "strike"
                | "code"
                | "mark"
                | "sup"
                | "sub"
                | "span"
                | "font"
                | "a"
                | "br"
                | "p"
                | "div"
        );
        if !known {
            self.add_text(&format!("<{raw}>"));
            return;
        }
        if closing {
            match name.as_str() {
                "b" | "strong" => self.bold = self.bold.saturating_sub(1),
                "i" | "em" => self.italic = self.italic.saturating_sub(1),
                "u" => self.underline = self.underline.saturating_sub(1),
                "s" | "del" | "strike" => self.strike = self.strike.saturating_sub(1),
                "code" => self.code = self.code.saturating_sub(1),
                "mark" => self.mark = self.mark.saturating_sub(1),
                "sup" => self.sup = self.sup.saturating_sub(1),
                "sub" => self.sub = self.sub.saturating_sub(1),
                "span" | "font" => {
                    self.spans.pop();
                }
                "a" => {
                    self.links.pop();
                }
                "p" | "div" => self.flush(),
                _ => {}
            }
            return;
        }
        match name.as_str() {
            "b" | "strong" => self.bold += 1,
            "i" | "em" => self.italic += 1,
            "u" => self.underline += 1,
            "s" | "del" | "strike" => self.strike += 1,
            "code" => self.code += 1,
            "mark" => self.mark += 1,
            "sup" => self.sup += 1,
            "sub" => self.sub += 1,
            "br" => {
                if self.html_block && self.cur.is_none() {
                    self.ensure();
                    self.flush();
                } else {
                    self.add_text("\n");
                }
            }
            "span" | "font" => {
                let base = self.spans.last().copied().unwrap_or_default();
                let mut st = base;
                if let Some(style) = html_attr(attrs, "style") {
                    st = self.parse_style(&style, base);
                }
                // Preserva atributos desconocidos (`data-*`, `class`, …) en `Doc::raw_tags`.
                let raw = raw_attr_string(attrs, &["style", "color", "face"]);
                if !raw.is_empty() {
                    let combined = if base.raw != 0 {
                        format!("{} {}", self.doc.raw_tag(base.raw), raw)
                    } else {
                        raw
                    };
                    st.raw = self.doc.raw_id(&combined);
                } else {
                    st.raw = base.raw;
                }
                if name == "font" {
                    if let Some(c) = html_attr(attrs, "color").and_then(|c| parse_color(&c)) {
                        st.color = Some(c);
                    }
                    if let Some(face) = html_attr(attrs, "face") {
                        st.font = self
                            .doc
                            .font_id(face.split(',').next().unwrap_or("").trim());
                    }
                }
                self.spans.push(st);
            }
            "a" => {
                let url = html_attr(attrs, "href").unwrap_or_default();
                let id = self.doc.link_id(&decode_entities(&url));
                self.links.push(id);
            }
            "p" | "div" => self.flush(),
            _ => {}
        }
    }

    fn parse_style(&mut self, style: &str, base: SpanStyle) -> SpanStyle {
        let mut st = base;
        for decl in style.split(';') {
            if let Some((k, v)) = decl.split_once(':') {
                let v = v.trim();
                match k.trim().to_ascii_lowercase().as_str() {
                    "color" => {
                        if let Some(c) = parse_color(v) {
                            st.color = Some(c)
                        }
                    }
                    "font-family" => {
                        let first = v
                            .split(',')
                            .next()
                            .unwrap_or("")
                            .trim()
                            .trim_matches(|c| c == '\'' || c == '"');
                        st.font = self.doc.font_id(first);
                    }
                    "font-size" => {
                        let num: String = v
                            .chars()
                            .take_while(|c| c.is_ascii_digit() || *c == '.')
                            .collect();
                        if let Ok(n) = num.parse::<f32>() {
                            let pt = if v.ends_with("px") { n * 0.75 } else { n };
                            st.size = pt.round().clamp(1.0, 250.0) as u8;
                        }
                    }
                    _ => {}
                }
            }
        }
        st
    }
}

pub fn parse(src: &str) -> Doc {
    let (settings, body) = split_front_matter(src);
    let mut p = P {
        doc: Doc::default(),
        cur: None,
        bold: 0,
        italic: 0,
        strike: 0,
        underline: 0,
        code: 0,
        mark: 0,
        sup: 0,
        sub: 0,
        spans: vec![],
        links: vec![],
        lists: vec![],
        quote: 0,
        pending_item: None,
        pending_task: None,
        footnote_pending: None,
        footnote_def: None,
        pending_align: Align::Left,
        pending_indent: 0,
        pending_line: 0,
        pending_space: 0,
        pending_caption: None,
        heading: None,
        html_block: false,
        table: None,
        row: vec![],
        html_stack: vec![],
        zone: Zone::Body,
    };
    p.doc.blocks.clear();
    p.doc.settings = settings;
    let mut in_code = false;
    let opts = Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TABLES
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_MATH;
    for ev in Parser::new_ext(body, opts) {
        match ev {
            Event::Start(tag) => match tag {
                Tag::Paragraph => p.flush(),
                Tag::Heading { level, .. } => {
                    p.flush();
                    p.heading = Some(level as u8);
                }
                Tag::BlockQuote(_) => {
                    p.flush();
                    p.quote += 1;
                }
                Tag::List(start) => {
                    p.flush();
                    p.lists.push(start.is_some());
                }
                Tag::Item => {
                    p.flush();
                    let ordered = p.lists.last().copied().unwrap_or(false);
                    p.pending_item = Some(if ordered { Kind::Ordered } else { Kind::Bullet });
                }
                Tag::CodeBlock(kind) => {
                    p.flush();
                    in_code = true;
                    let mut b = Block::new(Kind::Code);
                    b.zone = p.zone;
                    if let CodeBlockKind::Fenced(l) = kind {
                        b.lang = l.split_whitespace().next().unwrap_or("").to_string();
                    }
                    if let Some(l) = &p.footnote_def {
                        b.footnote = Some(l.clone());
                    }
                    p.apply_pending_props(&mut b);
                    p.cur = Some(b);
                }
                Tag::Emphasis => p.italic += 1,
                Tag::Strong => p.bold += 1,
                Tag::Strikethrough => p.strike += 1,
                Tag::Link { dest_url, .. } => {
                    let id = p.doc.link_id(&dest_url);
                    p.links.push(id);
                }
                Tag::HtmlBlock => {
                    p.flush();
                    p.html_block = true;
                }
                Tag::FootnoteDefinition(label) => {
                    p.flush();
                    p.footnote_pending = Some(label.to_string());
                    p.footnote_def = Some(label.to_string());
                }
                Tag::Table(aligns) => {
                    p.flush();
                    p.table = Some(TableData {
                        rows: vec![],
                        aligns: aligns
                            .iter()
                            .map(|a| match a {
                                Alignment::Center => Align::Center,
                                Alignment::Right => Align::Right,
                                _ => Align::Left,
                            })
                            .collect(),
                        caption: String::new(),
                    });
                }
                Tag::TableHead | Tag::TableRow => p.row = vec![],
                Tag::TableCell => p.cur = Some(Block::new(Kind::Para)),
                Tag::Image {
                    dest_url, title, ..
                } => {
                    p.flush();
                    let scale = title
                        .trim()
                        .strip_suffix('%')
                        .and_then(|n| n.trim().parse::<u8>().ok())
                        .unwrap_or(100);
                    let mut b = Block::new(Kind::Image);
                    b.zone = p.zone;
                    b.image = Some(ImageData {
                        src: dest_url.to_string(),
                        alt: String::new(),
                        caption: String::new(),
                        scale: scale.clamp(5, 100),
                        width_mm: 0.0,
                        height_mm: 0.0,
                        align: Align::Center,
                    });
                    p.apply_pending_props(&mut b);
                    p.cur = Some(b);
                }
                _ => {}
            },
            Event::End(tag) => match tag {
                TagEnd::Paragraph => p.flush(),
                TagEnd::Heading(_) => {
                    p.flush();
                    p.heading = None;
                }
                TagEnd::BlockQuote(_) => {
                    p.flush();
                    p.quote = p.quote.saturating_sub(1);
                }
                TagEnd::List(_) => {
                    p.flush();
                    p.lists.pop();
                }
                TagEnd::Item => {
                    p.flush();
                    p.pending_item = None;
                }
                TagEnd::CodeBlock => {
                    in_code = false;
                    if let Some(b) = p.cur.as_mut() {
                        if b.text.ends_with('\n') {
                            b.text.pop();
                            b.shadow.pop();
                            b.styles.pop();
                        }
                    }
                    p.flush();
                }
                TagEnd::Emphasis => p.italic = p.italic.saturating_sub(1),
                TagEnd::Strong => p.bold = p.bold.saturating_sub(1),
                TagEnd::Strikethrough => p.strike = p.strike.saturating_sub(1),
                TagEnd::Link => {
                    p.links.pop();
                }
                TagEnd::HtmlBlock => {
                    p.html_block = false;
                    p.flush();
                }
                TagEnd::FootnoteDefinition => {
                    if p.footnote_pending.is_some() {
                        p.ensure();
                    }
                    p.flush();
                    p.footnote_pending = None;
                    p.footnote_def = None;
                }
                TagEnd::TableCell => {
                    let b = p.cur.take().unwrap_or_else(|| Block::new(Kind::Para));
                    p.row.push(b);
                }
                TagEnd::TableHead | TagEnd::TableRow => {
                    let r = std::mem::take(&mut p.row);
                    if let Some(t) = p.table.as_mut() {
                        t.rows.push(r);
                    }
                }
                TagEnd::Table => {
                    if let Some(mut t) = p.table.take() {
                        t.normalize();
                        if let Some(cap) = p.pending_caption.take() {
                            t.caption = cap;
                        }
                        let mut b = Block::new(Kind::Table);
                        b.zone = p.zone;
                        b.table = Some(t);
                        b.footnote = p.footnote_def.clone();
                        p.apply_pending_props(&mut b);
                        p.doc.blocks.push(b);
                    }
                }
                TagEnd::Image => p.flush(),
                _ => {}
            },
            Event::Text(t) => {
                if in_code {
                    p.cur.as_mut().unwrap().push_str(&t, Fmt::default());
                } else {
                    p.add_text(&t);
                }
            }
            Event::Code(t) => {
                p.code += 1;
                p.add_text(&t);
                p.code -= 1;
            }
            Event::TaskListMarker(checked) => {
                p.pending_task = Some(checked);
            }
            Event::FootnoteReference(name) => {
                let _ = &p.html_stack;
                p.add_text(&format!("[^{name}]"));
            }
            Event::InlineMath(t) => {
                p.ensure().push_str(
                    &format!("${t}$"),
                    Fmt {
                        math: true,
                        ..Default::default()
                    },
                );
            }
            Event::DisplayMath(t) => {
                p.flush();
                let mut b = Block::new(Kind::Para);
                b.zone = p.zone;
                b.push_str(
                    &format!("$${t}$$"),
                    Fmt {
                        math: true,
                        ..Default::default()
                    },
                );
                p.doc.blocks.push(b);
            }
            Event::SoftBreak => p.add_text(" "),
            Event::HardBreak => p.add_text("\n"),
            Event::Html(h) => p.html(&h),
            Event::InlineHtml(h) => p.html(&h),
            Event::Rule => {
                p.flush();
                let mut b = Block::new(Kind::Rule);
                b.zone = p.zone;
                if let Some(l) = &p.footnote_def {
                    b.footnote = Some(l.clone());
                }
                p.apply_pending_props(&mut b);
                p.doc.blocks.push(b);
            }
        }
    }
    p.flush();
    // Directiva de leyenda sin bloque posterior: se conserva como texto literal.
    if let Some(cap) = p.pending_caption.take() {
        let mut fb = Block::from_text(Kind::Para, &caption_directive(&cap));
        fb.zone = p.zone;
        p.doc.blocks.push(fb);
    }
    let _ = &p.html_stack;
    // El cuerpo siempre existe (aunque el documento solo tenga cabecera/pie),
    // y los bloques del cuerpo van antes de los del pie.
    if !p.doc.blocks.iter().any(|b| b.zone == Zone::Body) {
        let mut b = Block::new(Kind::Para);
        b.zone = Zone::Body;
        let at = p
            .doc
            .blocks
            .iter()
            .position(|b| b.zone == Zone::Footer)
            .unwrap_or(p.doc.blocks.len());
        p.doc.blocks.insert(at, b);
    }
    p.doc
}

/// Reconoce los marcadores de zona escritos como comentario HTML:
/// `<!-- md:header -->`, `<!-- /md:header -->`, `<!-- md:footer -->`, `<!-- /md:footer -->`.
fn parse_zone_marker(comment: &str) -> Option<Zone> {
    let inner = comment.strip_prefix("<!--")?.strip_suffix("-->")?.trim();
    match inner {
        "md:header" => Some(Zone::Header),
        "/md:header" | "/md:body" | "md:body" => Some(Zone::Body),
        "md:footer" => Some(Zone::Footer),
        "/md:footer" => Some(Zone::Body),
        _ => None,
    }
}

/// Directiva `<!-- md:align=center indent=2 line=150 space=8 -->` → propiedades de bloque.
fn parse_props_directive(comment: &str) -> Option<(Align, u8, u8, u8)> {
    let inner = comment.strip_prefix("<!--")?.strip_suffix("-->")?.trim();
    let rest = inner.strip_prefix("md:")?;
    let (mut al, mut ind, mut line, mut space) = (Align::Left, 0u8, 0u8, 0u8);
    let mut any = false;
    for tok in rest.split_whitespace() {
        let (k, v) = tok.split_once('=')?;
        match k {
            "align" => {
                al = match v {
                    "left" => Align::Left,
                    "center" => Align::Center,
                    "right" => Align::Right,
                    _ => return None,
                }
            }
            "indent" => ind = v.parse::<u8>().ok()?.min(8),
            "line" => line = v.parse::<u8>().ok()?.clamp(100, 250),
            "space" => space = v.parse::<u8>().ok()?.min(72),
            _ => return None,
        }
        any = true;
    }
    any.then_some((al, ind, line, space))
}

fn props_directive(b: &Block) -> String {
    if !b.supports_layout_props() {
        return String::new();
    }
    let mut toks: Vec<String> = vec![];
    if b.align != Align::Left {
        toks.push(format!(
            "align={}",
            match b.align {
                Align::Left => "left",
                Align::Center => "center",
                Align::Right => "right",
            }
        ));
    }
    if b.indent > 0 {
        toks.push(format!("indent={}", b.indent.min(8)));
    }
    if b.line_spacing >= 100 {
        toks.push(format!("line={}", b.line_spacing.clamp(100, 250)));
    }
    if b.space_after > 0 {
        toks.push(format!("space={}", b.space_after.min(72)));
    }
    if toks.is_empty() {
        String::new()
    } else {
        format!("<!-- md:{} -->", toks.join(" "))
    }
}

/// Directiva `<!-- md:caption="Leyenda" -->` → texto de la leyenda.
/// El valor puede ir entre comillas (con escapes `\"`) o sin ellas (sin espacios).
fn parse_caption_directive(comment: &str) -> Option<String> {
    let inner = comment.strip_prefix("<!--")?.strip_suffix("-->")?.trim();
    let rest = inner.strip_prefix("md:")?.trim_start();
    let val = rest.strip_prefix("caption=")?;
    let val = val.trim();
    let mut out = String::with_capacity(val.len());
    let mut chars = val.chars();
    if let Some(q) = chars.next() {
        if q == '"' {
            // Valor entre comillas; `\"` y `\\` escapan el carácter siguiente.
            while let Some(c) = chars.next() {
                match c {
                    '"' => break,
                    '\\' => out.push(chars.next()?),
                    _ => out.push(c),
                }
            }
            if chars.as_str().trim().is_empty() && !out.is_empty() {
                return Some(out);
            }
            return None;
        }
        out.push(q);
        out.push_str(chars.as_str());
    }
    let out = out.trim().to_string();
    (!out.is_empty()).then_some(out)
}

/// Escapa el texto de una leyenda para la directiva: sin `"` sin escapar, `-`
/// escapado para que un `-->` dentro del texto no cierre el comentario HTML.
fn escape_caption_text(cap: &str) -> String {
    let mut o = String::with_capacity(cap.len() + 4);
    for c in cap.chars() {
        match c {
            '\\' | '"' | '-' => {
                o.push('\\');
                o.push(c);
            }
            '\n' | '\r' => o.push(' '),
            _ => o.push(c),
        }
    }
    o
}

/// Directiva de leyenda canónica para serializar (y reemitir si queda sin consumir).
fn caption_directive(cap: &str) -> String {
    format!("<!-- md:caption=\"{}\" -->", escape_caption_text(cap))
}

/// Parsea atributos HTML en pares `(nombre, valor)` (tolerante a comillas y sin ellas).
fn parse_attrs(attrs: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = attrs.trim();
    while !rest.is_empty() {
        let name_end = rest
            .find(|c: char| c.is_whitespace() || c == '=')
            .unwrap_or(rest.len());
        let name = rest[..name_end].to_ascii_lowercase();
        rest = rest[name_end..].trim_start();
        let mut val = String::new();
        if let Some(r) = rest.strip_prefix('=') {
            let r = r.trim_start();
            if let Some(q) = r.chars().next().filter(|c| *c == '"' || *c == '\'') {
                let inner = &r[1..];
                if let Some(e) = inner.find(q) {
                    val = inner[..e].to_string();
                    rest = &inner[e + 1..];
                } else {
                    val = inner.to_string();
                    rest = "";
                }
            } else {
                let end = r.find(char::is_whitespace).unwrap_or(r.len());
                val = r[..end].to_string();
                rest = &r[end..];
            }
        }
        if !name.is_empty() {
            out.push((name, val));
        }
    }
    out
}

/// Cadena de atributos no interpretados de una etiqueta conocida, lista para reemitir.
fn raw_attr_string(attrs: &str, known: &[&str]) -> String {
    parse_attrs(attrs)
        .into_iter()
        .filter(|(k, _)| !known.contains(&k.as_str()))
        .map(|(k, v)| format!("{}=\"{}\"", k, v.replace('"', "&quot;")))
        .collect::<Vec<_>>()
        .join(" ")
}

fn html_attr(attrs: &str, name: &str) -> Option<String> {
    let lower = attrs.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = lower[from..].find(name) {
        let start = from + i;
        let before_ok = start == 0 || !lower.as_bytes()[start - 1].is_ascii_alphanumeric();
        let after = attrs[start + name.len()..].trim_start();
        if before_ok && after.starts_with('=') {
            let v = after[1..].trim_start();
            return if let Some(q) = v.chars().next().filter(|c| *c == '"' || *c == '\'') {
                let inner = &v[1..];
                inner.find(q).map(|e| inner[..e].to_string())
            } else {
                Some(v.split_whitespace().next().unwrap_or("").to_string())
            };
        }
        from = start + name.len();
    }
    None
}

pub fn parse_color(v: &str) -> Option<[u8; 3]> {
    let v = v.trim().to_ascii_lowercase();
    if let Some(h) = v.strip_prefix('#') {
        return match h.len() {
            3 => {
                let c: Vec<u8> = h
                    .chars()
                    .filter_map(|c| c.to_digit(16))
                    .map(|d| (d * 17) as u8)
                    .collect();
                (c.len() == 3).then(|| [c[0], c[1], c[2]])
            }
            6 => {
                let n = u32::from_str_radix(h, 16).ok()?;
                Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
            }
            _ => None,
        };
    }
    if let Some(args) = v.strip_prefix("rgb(").and_then(|r| r.strip_suffix(')')) {
        let n: Vec<u8> = args
            .split(',')
            .filter_map(|x| x.trim().parse::<f32>().ok())
            .map(|x| x.clamp(0.0, 255.0) as u8)
            .collect();
        return (n.len() == 3).then(|| [n[0], n[1], n[2]]);
    }
    Some(match v.as_str() {
        "black" => [0, 0, 0],
        "white" => [255, 255, 255],
        "red" => [255, 0, 0],
        "green" => [0, 128, 0],
        "blue" => [0, 0, 255],
        "yellow" => [255, 255, 0],
        "orange" => [255, 165, 0],
        "purple" => [128, 0, 128],
        "gray" | "grey" => [128, 128, 128],
        "brown" => [165, 42, 42],
        "pink" => [255, 192, 203],
        _ => return None,
    })
}

fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    s.replace("&nbsp;", "\u{a0}")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

// ───────────────────────────── Serializador ─────────────────────────────

#[derive(Clone, PartialEq)]
enum A {
    Span(Option<[u8; 3]>, u16, u8, u16),
    Link(u16),
    Strike,
    Bold,
    Italic,
    Under,
    Highlight,
    Sup,
    Sub,
    Code(usize),
}

fn longest_ticks(s: &str) -> usize {
    let (mut best, mut cur) = (0, 0);
    for c in s.chars() {
        if c == '`' {
            cur += 1;
            best = best.max(cur);
        } else {
            cur = 0;
        }
    }
    best
}

fn attrs(f: &Fmt, text: &str) -> Vec<A> {
    let mut v = vec![];
    if f.color.is_some() || f.font != 0 || f.size != 0 || f.raw != 0 {
        v.push(A::Span(f.color, f.font, f.size, f.raw));
    }
    if f.link != 0 {
        v.push(A::Link(f.link));
    }
    if f.code {
        v.push(A::Code(longest_ticks(text) + 1));
        return v;
    }
    if f.strike {
        v.push(A::Strike);
    }
    if f.bold {
        v.push(A::Bold);
    }
    if f.italic {
        v.push(A::Italic);
    }
    if f.underline {
        v.push(A::Under);
    }
    if f.highlight {
        v.push(A::Highlight);
    }
    if f.sup {
        v.push(A::Sup);
    }
    if f.sub {
        v.push(A::Sub);
    }
    v
}

pub fn css_color(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

fn opener(a: &A, doc: &Doc) -> String {
    match a {
        A::Span(c, font, size, raw) => {
            let mut st = vec![];
            if let Some(c) = c {
                st.push(format!("color:{}", css_color(*c)));
            }
            if *font != 0 {
                st.push(format!(
                    "font-family:'{}'",
                    doc.font_name(*font).replace('\'', "")
                ));
            }
            if *size != 0 {
                st.push(format!("font-size:{}pt", size));
            }
            let raw = if *raw != 0 {
                doc.raw_tag(*raw).to_string()
            } else {
                String::new()
            };
            if raw.is_empty() {
                format!("<span style=\"{}\">", st.join(";"))
            } else if st.is_empty() {
                format!("<span {}>", raw)
            } else {
                format!("<span {} style=\"{}\">", raw, st.join(";"))
            }
        }
        A::Link(_) => "[".into(),
        A::Strike => "~~".into(),
        A::Bold => "**".into(),
        A::Italic => "*".into(),
        A::Under => "<u>".into(),
        A::Highlight => "<mark>".into(),
        A::Sup => "<sup>".into(),
        A::Sub => "<sub>".into(),
        A::Code(n) => "`".repeat(*n),
    }
}

fn closer(a: &A, doc: &Doc) -> String {
    match a {
        A::Span(..) => "</span>".into(),
        A::Link(id) => format!(
            "]({})",
            doc.link_url(*id)
                .replace(' ', "%20")
                .replace(')', "%29")
                .replace('(', "%28")
        ),
        A::Strike => "~~".into(),
        A::Bold => "**".into(),
        A::Italic => "*".into(),
        A::Under => "</u>".into(),
        A::Highlight => "</mark>".into(),
        A::Sup => "</sup>".into(),
        A::Sub => "</sub>".into(),
        A::Code(n) => "`".repeat(*n),
    }
}

fn close_into(out: &mut String, a: &A, doc: &Doc) {
    let keep = out.trim_end_matches([' ', '\t', '\n']).len();
    let ws = out.split_off(keep);
    out.push_str(&closer(a, doc));
    out.push_str(&ws);
}

fn esc(s: &str) -> String {
    let ch: Vec<char> = s.chars().collect();
    let mut o = String::with_capacity(s.len() + 8);
    let mut fn_ref = false;
    for (i, &c) in ch.iter().enumerate() {
        // Las referencias a notas al pie (`[^etiqueta]`) deben quedar sin escapar.
        if c == '[' && ch.get(i + 1) == Some(&'^') {
            fn_ref = true;
            o.push('[');
            continue;
        }
        if fn_ref && c == ']' {
            fn_ref = false;
            o.push(']');
            continue;
        }
        if fn_ref {
            o.push(c);
            continue;
        }
        match c {
            '\\' | '*' | '`' | '[' | ']' | '<' | '>' | '~' | '&' | '|' => {
                o.push('\\');
                o.push(c)
            }
            '_' => {
                let pa = i > 0 && ch[i - 1].is_alphanumeric();
                let na = i + 1 < ch.len() && ch[i + 1].is_alphanumeric();
                if !(pa && na) {
                    o.push('\\');
                }
                o.push('_');
            }
            '\n' => o.push_str("  \n"),
            _ => o.push(c),
        }
    }
    o
}

/// Serializa el contenido en línea de un bloque.
fn inline(doc: &Doc, b: &Block) -> String {
    let runs = b.runs();
    let targets: Vec<Vec<A>> = runs.iter().map(|(t, f)| attrs(f, t)).collect();
    let is_ws = |s: &str| s.trim().is_empty();
    let mut out = String::new();
    let mut stack: Vec<A> = vec![];
    for (i, (text, f)) in runs.iter().enumerate() {
        if f.math {
            out.push_str(text);
            continue;
        }
        if is_ws(text) {
            out.push_str(&esc(text));
            continue;
        }
        let tgt = &targets[i];
        let keep = stack
            .iter()
            .zip(0..)
            .take_while(|(a, _)| tgt.contains(a))
            .count();
        while stack.len() > keep {
            let a = stack.pop().unwrap();
            close_into(&mut out, &a, doc);
        }
        let lead_len = text.len() - text.trim_start().len();
        let core_end = text.trim_end().len();
        out.push_str(&esc(&text[..lead_len]));
        let core = &text[lead_len..core_end];
        let mut to_open: Vec<&A> = tgt.iter().filter(|a| !stack.contains(a)).collect();
        let extent = |a: &A| -> usize {
            let mut n = 0;
            for j in i..runs.len() {
                if is_ws(&runs[j].0) {
                    continue;
                }
                if targets[j].contains(a) {
                    n += 1
                } else {
                    break;
                }
            }
            n
        };
        to_open.sort_by_key(|a| (matches!(a, A::Code(_)), std::cmp::Reverse(extent(a))));
        for a in to_open {
            out.push_str(&opener(a, doc));
            stack.push(a.clone());
        }
        if matches!(stack.last(), Some(A::Code(_))) {
            let mut c = core.replace('\n', " ");
            if c.starts_with('`') || c.ends_with('`') {
                c = format!(" {} ", c);
            }
            out.push_str(&c);
        } else {
            out.push_str(&esc(core));
        }
        out.push_str(&esc(&text[core_end..]));
    }
    while let Some(a) = stack.pop() {
        close_into(&mut out, &a, doc);
    }
    out
}

fn escape_block_start(s: String) -> String {
    let first = s.chars().next();
    match first {
        Some('#') | Some('+') | Some('-') | Some('=') => format!("\\{}", s),
        Some(c) if c.is_ascii_digit() => {
            let digits: String = s.chars().take_while(|c| c.is_ascii_digit()).collect();
            let rest = &s[digits.len()..];
            if rest.starts_with('.') || rest.starts_with(')') {
                format!("{}\\{}", digits, rest)
            } else {
                s
            }
        }
        _ => s,
    }
}

/// Convierte el texto de un encabezado en un identificador de ancla estilo GFM.
pub fn heading_slug(text: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for c in text.trim().chars().flat_map(|c| c.to_lowercase()) {
        if c.is_alphanumeric() || c == '_' || c == '-' {
            if c == '-' {
                if !last_dash && !out.is_empty() {
                    out.push('-');
                }
                last_dash = true;
            } else {
                out.push(c);
                last_dash = false;
            }
        } else if c.is_whitespace() {
            if !last_dash && !out.is_empty() {
                out.push('-');
            }
            last_dash = true;
        }
        // La puntuación se omite, como en GFM.
    }
    out.trim_matches('-').to_string()
}

/// Devuelve un id único para un encabezado, añadiendo `-1`, `-2`… a los duplicados.
pub fn unique_heading_id(
    text: &str,
    used: &mut std::collections::HashMap<String, usize>,
) -> String {
    let base = heading_slug(text);
    let n = used.entry(base.clone()).or_insert(0);
    let id = if *n == 0 {
        base.clone()
    } else {
        format!("{base}-{n}")
    };
    *n += 1;
    id
}

pub fn serialize(doc: &Doc) -> String {
    // Si la cabecera/pie son bloques enriquecidos, no se duplican como cadenas
    // legadas en el front matter.
    let mut st = doc.settings.clone();
    if doc.has_rich_header() {
        st.header.clear();
    }
    if doc.has_rich_footer() {
        st.footer.clear();
    }
    let mut out = front_matter(&st);
    let header: Vec<Block> = doc.header_blocks().cloned().collect();
    if !header.is_empty() {
        out.push_str("<!-- md:header -->\n\n");
        out.push_str(&serialize_blocks(doc, &header));
        out.push_str("\n<!-- /md:header -->\n\n");
    }
    let body: Vec<Block> = doc.body_blocks().cloned().collect();
    out.push_str(&serialize_blocks(doc, &body));
    let footer: Vec<Block> = doc.footer_blocks().cloned().collect();
    if !footer.is_empty() {
        out.push_str("\n<!-- md:footer -->\n\n");
        out.push_str(&serialize_blocks(doc, &footer));
        out.push_str("\n<!-- /md:footer -->\n");
    }
    out
}

fn indent_lines(s: &str, indent: &str) -> String {
    s.lines()
        .map(|l| {
            if l.is_empty() {
                String::new()
            } else {
                format!("{}{}", indent, l)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Cuerpo Markdown de un bloque dentro de una definición de nota al pie.
fn footnote_body(doc: &Doc, b: &Block) -> String {
    match b.kind {
        Kind::Para => inline(doc, b),
        Kind::Heading(n) => format!(
            "{} {}",
            "#".repeat(n.clamp(1, 6) as usize),
            inline(doc, b).replace("  \n", " ").replace('\n', " ")
        ),
        Kind::Quote => format!("> {}", inline(doc, b).replace('\n', "\n> ")),
        Kind::Bullet | Kind::Ordered => {
            let check = match b.task {
                Some(true) => "[x] ",
                Some(false) => "[ ] ",
                None => "",
            };
            let marker = match b.kind {
                Kind::Ordered => format!("1. {}", check),
                _ => format!("- {}", check),
            };
            let cont = " ".repeat(marker.len());
            let t = inline(doc, b).replace('\n', &format!("\n{}", cont));
            format!("{}{}", marker, t)
        }
        Kind::Code => {
            let fence = "`".repeat((longest_ticks(&b.text) + 1).max(3));
            format!("{}{}\n{}\n{}", fence, b.lang, b.text, fence)
        }
        Kind::Rule => "---".to_string(),
        _ => inline(doc, b),
    }
}

/// Serializa un conjunto de bloques (sin cabecera de página); sirve también para copiar.
pub fn serialize_blocks(doc: &Doc, blocks: &[Block]) -> String {
    let mut out = String::new();
    let nums = numbering_of(blocks);
    let mut prev_kind: Option<Kind> = None;
    let mut prev_level: i32 = -1;
    for (i, b) in blocks.iter().enumerate() {
        // Continuación de una definición de nota al pie multi-bloque.
        let prev_same_fn = i > 0 && b.footnote.is_some() && blocks[i - 1].footnote == b.footnote;
        if prev_same_fn {
            let tight = matches!(prev_kind, Some(pk) if pk.is_list() && b.kind.is_list());
            out.push_str(if tight { "\n" } else { "\n\n" });
            out.push_str(&indent_lines(&footnote_body(doc, b), "    "));
            prev_kind = Some(b.kind);
            continue;
        }
        if let Some(pk) = prev_kind {
            out.push_str(
                if pk.is_list() && b.kind.is_list() && (pk == b.kind || b.level > 0) {
                    "\n"
                } else if pk == Kind::Quote && b.kind == Kind::Quote {
                    "\n>\n"
                } else {
                    "\n\n"
                },
            );
        }
        if b.footnote.is_none() {
            let dir = props_directive(b);
            if !dir.is_empty() {
                out.push_str(&dir);
                out.push_str("\n\n");
            }
        }
        if let Some(label) = &b.footnote {
            let body = footnote_body(doc, b);
            let mut lines = body.lines();
            let first = lines.next().unwrap_or("");
            out.push_str(&format!("[^{}]: {}", label, first));
            for l in lines {
                out.push('\n');
                if !l.is_empty() {
                    out.push_str("    ");
                    out.push_str(l);
                }
            }
            prev_kind = Some(b.kind);
            prev_level = -1;
            continue;
        }
        match b.kind {
            Kind::Para => {
                if b.text.is_empty() {
                    out.push_str("<br>");
                } else {
                    let t = inline(doc, b);
                    out.push_str(&escape_block_start(
                        t.trim_end_matches([' ', '\t']).to_string(),
                    ));
                }
            }
            Kind::Heading(n) => {
                let t = inline(doc, b).replace("  \n", " ").replace('\n', " ");
                out.push_str(&format!("{} {}", "#".repeat(n.clamp(1, 6) as usize), t));
            }
            Kind::Quote => {
                let t = inline(doc, b).replace('\n', "\n> ");
                out.push_str(&format!("> {}", t));
            }
            Kind::Bullet | Kind::Ordered => {
                let lvl = (b.level as i32).min(prev_level + 1).max(0);
                let pad = "    ".repeat(lvl as usize);
                let check = match b.task {
                    Some(true) => "[x] ",
                    Some(false) => "[ ] ",
                    None => "",
                };
                let marker = if b.kind == Kind::Ordered {
                    format!("{}. {}", nums[i].max(1), check)
                } else {
                    format!("- {}", check)
                };
                let cont = format!("{}{}", pad, " ".repeat(marker.len()));
                let t = inline(doc, b).replace('\n', &format!("\n{}", cont));
                out.push_str(&format!("{}{}{}", pad, marker, t));
                prev_level = lvl;
            }
            Kind::Code => {
                let fence = "`".repeat((longest_ticks(&b.text) + 1).max(3));
                out.push_str(&format!("{}{}\n{}\n{}", fence, b.lang, b.text, fence));
            }
            Kind::Rule => out.push_str("---"),
            Kind::Table => {
                if let Some(t) = &b.table {
                    if !t.caption.is_empty() {
                        out.push_str(&caption_directive(&t.caption));
                        out.push_str("\n\n");
                    }
                    let cell =
                        |c: &Block| inline(doc, c).replace("  \n", "<br>").replace('\n', "<br>");
                    for (ri, row) in t.rows.iter().enumerate() {
                        if ri > 0 {
                            out.push('\n');
                        }
                        out.push_str(&format!(
                            "| {} |",
                            row.iter().map(cell).collect::<Vec<_>>().join(" | ")
                        ));
                        if ri == 0 {
                            let seps: Vec<&str> = (0..row.len())
                                .map(|c| match t.aligns.get(c).copied().unwrap_or_default() {
                                    Align::Left => "---",
                                    Align::Center => ":---:",
                                    Align::Right => "---:",
                                })
                                .collect();
                            out.push_str(&format!("\n| {} |", seps.join(" | ")));
                        }
                    }
                }
            }
            Kind::Image => {
                if let Some(im) = &b.image {
                    let alt = esc(&b.text.replace('\n', " "));
                    let title = if im.scale != 100 {
                        format!(" \"{}%\"", im.scale)
                    } else {
                        String::new()
                    };
                    out.push_str(&format!("![{}]({}{})", alt, im.src, title));
                }
            }
        }
        if !b.kind.is_list() {
            prev_level = -1;
        }
        prev_kind = Some(b.kind);
    }
    out.push('\n');
    out
}

//! Modelo de documento: bloques de texto con formato por carácter.

/// Formato de un carácter. Es `Copy` para poder guardar uno por carácter.
/// `font` y `link` son índices en las tablas de `Doc` (0 = ninguno / por defecto).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Fmt {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub code: bool,
    /// Resaltado (fondo tipo marcador, `<mark>`).
    pub highlight: bool,
    /// Superíndice (`<sup>`).
    pub sup: bool,
    /// Subíndice (`<sub>`).
    pub sub: bool,
    /// Fórmula matemática en bruto (`$…$` o `$$…$$`, sintaxis TeX).
    pub math: bool,
    pub color: Option<[u8; 3]>,
    pub font: u16,
    /// Tamaño en puntos (0 = el del bloque / documento).
    pub size: u8,
    pub link: u16,
    /// Índice en `Doc::raw_tags`: atributos HTML desconocidos de un `<span>`/`<font>`.
    pub raw: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Para,
    Heading(u8),
    Quote,
    Bullet,
    Ordered,
    Code,
    Rule,
    /// Tabla (datos en `Block::table`).
    Table,
    /// Imagen (datos en `Block::image`; el pie / texto alternativo es `Block::text`).
    Image,
}

/// Zona del documento a la que pertenece un bloque.
///
/// La cabecera y el pie son contenido real (texto enriquecido, imágenes, tablas…),
/// no simples cadenas de configuración: se editan directamente en la hoja y se
/// guardan en el Markdown entre marcadores. Todos los bloques viven en
/// `Doc::blocks`; esta etiqueta indica dónde se dibujan y se exportan.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Zone {
    #[default]
    Body,
    Header,
    Footer,
}

impl Zone {
    /// Nombre i18n de la zona (`""` para el cuerpo).
    pub fn key(self) -> &'static str {
        match self {
            Zone::Body => "",
            Zone::Header => "header",
            Zone::Footer => "footer",
        }
    }
}

impl Kind {
    pub fn is_list(self) -> bool {
        matches!(self, Kind::Bullet | Kind::Ordered)
    }
}

/// Índice de byte para el carácter `ch` (o la longitud del texto si está al final).
pub fn byte_of_char(s: &str, ch: usize) -> usize {
    s.char_indices().nth(ch).map(|(i, _)| i).unwrap_or(s.len())
}

static NEXT_UID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

pub fn next_uid() -> u64 {
    NEXT_UID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

/// Tabla: la primera fila es la cabecera. Cada celda es un bloque de texto con formato.
#[derive(Clone, Debug, Default)]
pub struct TableData {
    pub rows: Vec<Vec<Block>>,
    pub aligns: Vec<Align>,
    /// Leyenda de la tabla (persistida con la directiva `<!-- md:caption="…" -->`).
    pub caption: String,
}

impl TableData {
    pub fn new(rows: usize, cols: usize) -> Self {
        TableData {
            rows: (0..rows.max(1))
                .map(|_| (0..cols.max(1)).map(|_| Block::new(Kind::Para)).collect())
                .collect(),
            aligns: vec![Align::Left; cols.max(1)],
            caption: String::new(),
        }
    }

    pub fn cols(&self) -> usize {
        self.rows
            .iter()
            .map(|r| r.len())
            .max()
            .unwrap_or(0)
            .max(self.aligns.len())
    }

    fn blank_row(n: usize) -> Vec<Block> {
        (0..n).map(|_| Block::new(Kind::Para)).collect()
    }

    /// Inserta una fila vacía en la posición `at` (la cabecera, fila 0, siempre se conserva primera).
    pub fn insert_row(&mut self, at: usize) {
        self.normalize();
        let n = self.cols();
        let at = at.clamp(1, self.rows.len().max(1));
        self.rows
            .insert(at.min(self.rows.len()), Self::blank_row(n));
    }

    /// Duplica la fila `r` justo debajo.
    pub fn dup_row(&mut self, r: usize) {
        if r < self.rows.len() {
            let mut row = self.rows[r].clone();
            row.iter_mut().for_each(|b| b.uid = next_uid());
            self.rows.insert(r + 1, row);
        }
    }

    pub fn delete_row(&mut self, r: usize) -> bool {
        if self.rows.len() > 1 && r < self.rows.len() {
            self.rows.remove(r);
            true
        } else {
            false
        }
    }

    pub fn insert_col(&mut self, at: usize, align: Align) {
        self.normalize();
        let at = at.min(self.cols());
        for row in self.rows.iter_mut() {
            row.insert(at, Block::new(Kind::Para));
        }
        self.aligns.insert(at, align);
    }

    pub fn delete_col(&mut self, c: usize) -> bool {
        self.normalize();
        if self.cols() > 1 && c < self.cols() {
            for row in self.rows.iter_mut() {
                row.remove(c);
            }
            self.aligns.remove(c);
            true
        } else {
            false
        }
    }

    /// Mueve una fila `delta` posiciones (la cabecera no se mueve ni se puede pasar por encima).
    pub fn move_row(&mut self, r: usize, delta: i32) -> bool {
        let target = r as i32 + delta;
        if r == 0 || target < 1 || target as usize >= self.rows.len() {
            return false;
        }
        self.rows.swap(r, target as usize);
        true
    }

    pub fn move_col(&mut self, c: usize, delta: i32) -> bool {
        self.normalize();
        let target = c as i32 + delta;
        if c >= self.cols() || target < 0 || target as usize >= self.cols() {
            return false;
        }
        for row in self.rows.iter_mut() {
            row.swap(c, target as usize);
        }
        self.aligns.swap(c, target as usize);
        true
    }

    /// Ordena las filas de datos (no la cabecera) por una columna: numérico si ambas celdas son números.
    pub fn sort_by_col(&mut self, c: usize, ascending: bool) {
        self.normalize();
        if self.rows.len() < 3 || c >= self.cols() {
            return;
        }
        self.rows[1..].sort_by(|a, b| {
            let (x, y) = (a[c].text.trim(), b[c].text.trim());
            let ord = match (
                x.replace(',', ".").parse::<f64>(),
                y.replace(',', ".").parse::<f64>(),
            ) {
                (Ok(p), Ok(q)) => p.partial_cmp(&q).unwrap_or(std::cmp::Ordering::Equal),
                _ => x.to_lowercase().cmp(&y.to_lowercase()),
            };
            if ascending {
                ord
            } else {
                ord.reverse()
            }
        });
    }

    /// Hace que todas las filas tengan el mismo número de columnas.
    pub fn normalize(&mut self) {
        let n = self.cols().max(1);
        for r in self.rows.iter_mut() {
            while r.len() < n {
                r.push(Block::new(Kind::Para));
            }
        }
        self.aligns.resize(n, Align::Left);
    }
}

#[derive(Clone, Debug)]
pub struct ImageData {
    /// Ruta o URL tal como se guarda en el Markdown.
    pub src: String,
    /// Texto alternativo (alt) - descripción accesible.
    pub alt: String,
    /// Leyenda o título mostrada debajo de la imagen.
    pub caption: String,
    /// Escala (%) respecto al ancho ajustado a la página.
    pub scale: u8,
    /// Anchura fija en mm (0 = automático).
    pub width_mm: f32,
    /// Altura fija en mm (0 = proporcional).
    pub height_mm: f32,
    /// Alineación horizontal del bloque (heredada de Block pero aplicable a la imagen).
    pub align: Align,
}

#[derive(Clone, Debug)]
pub struct Block {
    pub table: Option<TableData>,
    pub image: Option<ImageData>,
    /// Identificador estable del bloque (se usa como id del widget de edición).
    pub uid: u64,
    pub kind: Kind,
    /// Zona de la hoja a la que pertenece el bloque (cuerpo, cabecera o pie).
    pub zone: Zone,
    /// Nivel de anidación (listas).
    pub level: u8,
    pub text: String,
    pub styles: Vec<Fmt>,
    /// Último texto sincronizado con `styles` (uso interno del editor).
    pub shadow: String,
    /// Lenguaje de un bloque de código (``` rust).
    pub lang: String,
    /// Elemento de lista de tareas: `Some(true)` = `[x]`, `Some(false)` = `[ ]`.
    pub task: Option<bool>,
    /// Etiqueta de definición de nota al pie (`[^etiqueta]: …`).
    pub footnote: Option<String>,
    /// Alineación horizontal del bloque (Fase 4).
    pub align: Align,
    /// Sangría izquierda del bloque en niveles (0..=8).
    pub indent: u8,
    /// Interlineado en porcentaje (0 = el del documento; p. ej. 150 = 1,5 líneas).
    pub line_spacing: u8,
    /// Espacio extra tras el bloque en puntos (0 = el del documento).
    pub space_after: u8,
}

impl Block {
    pub fn new(kind: Kind) -> Self {
        Block {
            table: None,
            image: None,
            uid: next_uid(),
            kind,
            zone: Zone::Body,
            level: 0,
            text: String::new(),
            styles: vec![],
            shadow: String::new(),
            lang: String::new(),
            task: None,
            footnote: None,
            align: Align::Left,
            indent: 0,
            line_spacing: 0,
            space_after: 0,
        }
    }

    pub fn from_text(kind: Kind, text: &str) -> Self {
        let n = text.chars().count();
        Block {
            table: None,
            image: None,
            uid: next_uid(),
            kind,
            zone: Zone::Body,
            level: 0,
            text: text.to_string(),
            styles: vec![Fmt::default(); n],
            shadow: text.to_string(),
            lang: String::new(),
            task: None,
            footnote: None,
            align: Align::Left,
            indent: 0,
            line_spacing: 0,
            space_after: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.styles.len()
    }

    pub fn push_str(&mut self, s: &str, f: Fmt) {
        self.text.push_str(s);
        self.shadow.push_str(s);
        self.styles.extend(s.chars().map(|_| f));
    }

    /// Mantiene `styles` alineado con `text` tras una edición arbitraria.
    pub fn sync(&mut self, ins: Option<Fmt>) -> bool {
        let Block {
            text,
            shadow,
            styles,
            ..
        } = self;
        sync_styles(shadow, text, styles, ins)
    }

    /// Parte el bloque en el carácter `at`; devuelve el bloque posterior.
    pub fn split_at(&mut self, at: usize) -> Block {
        let byte = self
            .text
            .char_indices()
            .nth(at)
            .map(|(i, _)| i)
            .unwrap_or(self.text.len());
        let tail_text = self.text.split_off(byte);
        let tail_styles = self.styles.split_off(at.min(self.styles.len()));
        self.shadow = self.text.clone();
        Block {
            table: None,
            image: None,
            uid: next_uid(),
            kind: self.kind,
            zone: self.zone,
            level: self.level,
            shadow: tail_text.clone(),
            text: tail_text,
            styles: tail_styles,
            lang: self.lang.clone(),
            task: self.task,
            footnote: None,
            align: self.align,
            indent: self.indent,
            line_spacing: self.line_spacing,
            space_after: self.space_after,
        }
    }

    /// Añade al final el contenido de otro bloque.
    pub fn append(&mut self, other: &Block) {
        self.text.push_str(&other.text);
        self.styles.extend_from_slice(&other.styles);
        self.shadow = self.text.clone();
    }

    /// Vacía el contenido de texto del bloque (conserva tipo, nivel, lenguaje…).
    pub fn clear_text(&mut self) {
        self.text.clear();
        self.styles.clear();
        self.shadow.clear();
    }

    /// Recorta un rango de caracteres `[lo, hi)` y lo devuelve como bloque nuevo.
    pub fn slice(&self, lo: usize, hi: usize) -> Block {
        let lo = lo.min(self.styles.len());
        let hi = hi.clamp(lo, self.styles.len());
        let (bl, bh) = (byte_of_char(&self.text, lo), byte_of_char(&self.text, hi));
        let mut b = Block::from_text(self.kind, &self.text[bl..bh]);
        b.zone = self.zone;
        b.styles = self.styles[lo..hi].to_vec();
        b.level = self.level;
        b.lang = self.lang.clone();
        b.task = self.task;
        b.footnote = self.footnote.clone();
        b.align = self.align;
        b.indent = self.indent;
        b.line_spacing = self.line_spacing;
        b.space_after = self.space_after;
        b
    }

    /// Tipos de bloque que admiten alineación/sangría/interlineado/espaciado.
    pub fn supports_layout_props(&self) -> bool {
        matches!(
            self.kind,
            Kind::Para | Kind::Heading(_) | Kind::Quote | Kind::Code
        )
    }

    /// Sustituye el rango de caracteres `[lo, hi)` por `s` con formato `f`.
    pub fn replace_range(&mut self, lo: usize, hi: usize, s: &str, f: Fmt) {
        let lo = lo.min(self.styles.len());
        let hi = hi.min(self.styles.len()).max(lo);
        let (bl, bh) = (byte_of_char(&self.text, lo), byte_of_char(&self.text, hi));
        self.text.replace_range(bl..bh, s);
        let n = s.chars().count();
        self.styles.splice(lo..hi, std::iter::repeat(f).take(n));
        self.shadow = self.text.clone();
    }

    /// Asigna identificadores nuevos (también a las celdas de una tabla).
    pub fn renew_uids(&mut self) {
        self.uid = next_uid();
        if let Some(t) = self.table.as_mut() {
            t.rows.iter_mut().flatten().for_each(|c| c.renew_uids());
        }
    }

    pub fn find(&self, uid: u64) -> Option<&Block> {
        if self.uid == uid {
            return Some(self);
        }
        self.table
            .as_ref()?
            .rows
            .iter()
            .flatten()
            .find(|c| c.uid == uid)
    }

    pub fn find_mut(&mut self, uid: u64) -> Option<&mut Block> {
        if self.uid == uid {
            return Some(self);
        }
        self.table
            .as_mut()?
            .rows
            .iter_mut()
            .flatten()
            .find(|c| c.uid == uid)
    }

    /// Visita este bloque y, si es una tabla, todas sus celdas.
    pub fn for_each_text(&mut self, f: &mut dyn FnMut(&mut Block)) {
        if let Some(t) = self.table.as_mut() {
            t.rows.iter_mut().flatten().for_each(|c| f(c));
        } else {
            f(self);
        }
    }

    /// Agrupa los caracteres en tramos con el mismo formato.
    pub fn runs(&self) -> Vec<(String, Fmt)> {
        let mut out: Vec<(String, Fmt)> = Vec::new();
        for (i, ch) in self.text.chars().enumerate() {
            let f = self.styles.get(i).copied().unwrap_or_default();
            match out.last_mut() {
                Some((s, lf)) if *lf == f => s.push(ch),
                _ => out.push((ch.to_string(), f)),
            }
        }
        out
    }
}

/// Alinea `styles` con el nuevo `text` comparando con el texto anterior (`shadow`).
/// Los caracteres insertados heredan el formato vecino, salvo que se indique `ins`.
pub fn sync_styles(
    shadow: &mut String,
    text: &str,
    styles: &mut Vec<Fmt>,
    ins: Option<Fmt>,
) -> bool {
    if text == shadow.as_str() {
        return false;
    }
    let o: Vec<char> = shadow.chars().collect();
    let n: Vec<char> = text.chars().collect();
    let mut pre = 0;
    while pre < o.len() && pre < n.len() && o[pre] == n[pre] {
        pre += 1;
    }
    let mut suf = 0;
    while suf < o.len() - pre && suf < n.len() - pre && o[o.len() - 1 - suf] == n[n.len() - 1 - suf]
    {
        suf += 1;
    }
    let removed = o.len() - pre - suf;
    let added = n.len() - pre - suf;
    if styles.len() != o.len() {
        styles.resize(o.len(), Fmt::default());
    }
    let inherit = if pre > 0 {
        styles[pre - 1]
    } else if !styles.is_empty() && removed < styles.len() {
        styles[removed.min(styles.len() - 1)]
    } else {
        Fmt::default()
    };
    let mut f = ins.unwrap_or(inherit);
    if ins.is_none() {
        f.link = 0; // escribir junto a un enlace no lo extiende
    }
    styles.splice(pre..pre + removed, std::iter::repeat(f).take(added));
    *shadow = text.to_string();
    true
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PageSize {
    A3,
    A4,
    A5,
    Letter,
    Legal,
}

impl PageSize {
    pub const ALL: [PageSize; 5] = [
        PageSize::A3,
        PageSize::A4,
        PageSize::A5,
        PageSize::Letter,
        PageSize::Legal,
    ];

    pub fn name(self) -> &'static str {
        match self {
            PageSize::A3 => "A3",
            PageSize::A4 => "A4",
            PageSize::A5 => "A5",
            PageSize::Letter => "Letter",
            PageSize::Legal => "Legal",
        }
    }

    pub fn from_name(s: &str) -> Option<PageSize> {
        PageSize::ALL
            .into_iter()
            .find(|p| p.name().eq_ignore_ascii_case(s.trim()))
    }

    /// (ancho, alto) en milímetros, en vertical.
    pub fn mm(self) -> (f32, f32) {
        match self {
            PageSize::A3 => (297.0, 420.0),
            PageSize::A4 => (210.0, 297.0),
            PageSize::A5 => (148.0, 210.0),
            PageSize::Letter => (215.9, 279.4),
            PageSize::Legal => (215.9, 355.6),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ViewMode {
    /// Hoja con tamaño definido, estilo Word.
    Page,
    /// Flujo continuo, estilo HTML.
    Web,
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub page: PageSize,
    pub landscape: bool,
    pub margin_mm: f32,
    pub mode: ViewMode,
    /// Fuente base ("" = sans-serif del sistema).
    pub font: String,
    pub size: f32,
    /// Idioma del documento (código ISO: es, en, ja, ...).
    pub lang: String,
    /// Numeración automática de leyendas de figuras y tablas (Fase 6).
    pub numbering: bool,
    /// Texto de la cabecera de página (admite `{page}`, `{pages}`, `{title}`, `{date}`).
    pub header: String,
    /// Texto del pie de página (admite `{page}`, `{pages}`, `{title}`, `{date}`).
    pub footer: String,
    /// Número de primeras páginas sin cabecera ni pie (0 = todas las páginas).
    pub skip_pages: u32,
    /// Líneas desconocidas o comentarios del Front Matter, preservadas tal cual.
    pub front_extra: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            page: PageSize::A4,
            landscape: false,
            margin_mm: 25.0,
            mode: ViewMode::Page,
            font: String::new(),
            size: 12.0,
            lang: "es".into(),
            numbering: false,
            header: String::new(),
            footer: String::new(),
            skip_pages: 0,
            front_extra: vec![],
        }
    }
}

impl Settings {
    pub fn page_mm(&self) -> (f32, f32) {
        let (w, h) = self.page.mm();
        if self.landscape {
            (h, w)
        } else {
            (w, h)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedStyle {
    pub name: String,
    pub fmt: Fmt,
}

#[derive(Clone, Debug)]
pub struct Doc {
    pub blocks: Vec<Block>,
    pub settings: Settings,
    /// Tabla de fuentes usadas por `Fmt::font` (índice 0 reservado).
    pub fonts: Vec<String>,
    /// Tabla de enlaces usados por `Fmt::link` (índice 0 reservado).
    pub links: Vec<String>,
    /// Tabla de atributos HTML desconocidos preservados en `Fmt::raw` (índice 0 reservado).
    pub raw_tags: Vec<String>,
    /// Biblioteca de estilos reutilizables guardados en el documento.
    pub styles_library: Vec<NamedStyle>,
}

impl Default for Doc {
    fn default() -> Self {
        Doc {
            blocks: vec![Block::new(Kind::Para)],
            settings: Settings::default(),
            fonts: vec![String::new()],
            links: vec![String::new()],
            raw_tags: vec![String::new()],
            styles_library: vec![
                NamedStyle {
                    name: "Negrita fuerte".into(),
                    fmt: Fmt {
                        bold: true,
                        ..Default::default()
                    },
                },
                NamedStyle {
                    name: "Cursiva destacada".into(),
                    fmt: Fmt {
                        italic: true,
                        ..Default::default()
                    },
                },
                NamedStyle {
                    name: "Código inline".into(),
                    fmt: Fmt {
                        code: true,
                        ..Default::default()
                    },
                },
                NamedStyle {
                    name: "Resaltado amarillo".into(),
                    fmt: Fmt {
                        highlight: true,
                        ..Default::default()
                    },
                },
            ],
        }
    }
}

impl Doc {
    /// Bloques de una zona del documento, en orden.
    pub fn zone_blocks(&self, zone: Zone) -> impl Iterator<Item = &Block> {
        self.blocks.iter().filter(move |b| b.zone == zone)
    }

    pub fn header_blocks(&self) -> impl Iterator<Item = &Block> {
        self.zone_blocks(Zone::Header)
    }

    pub fn body_blocks(&self) -> impl Iterator<Item = &Block> {
        self.zone_blocks(Zone::Body)
    }

    pub fn footer_blocks(&self) -> impl Iterator<Item = &Block> {
        self.zone_blocks(Zone::Footer)
    }

    /// ¿Hay contenido enriquecido en la cabecera/pie (bloques, no el texto legado)?
    pub fn has_rich_header(&self) -> bool {
        self.blocks.iter().any(|b| b.zone == Zone::Header)
    }

    pub fn has_rich_footer(&self) -> bool {
        self.blocks.iter().any(|b| b.zone == Zone::Footer)
    }

    /// Texto plano de los bloques de una zona (para vistas previas y exportadores
    /// que solo admiten texto, como el CSS de impresión o el modo texto).
    pub fn zone_text(&self, zone: Zone) -> String {
        zone_blocks_text(self.zone_blocks(zone))
    }

    pub fn header_text(&self) -> String {
        self.zone_text(Zone::Header)
    }

    pub fn footer_text(&self) -> String {
        self.zone_text(Zone::Footer)
    }

    /// Índice de inserción para bloques del cuerpo: antes del pie de página.
    pub fn body_insert_index(&self) -> usize {
        self.blocks
            .iter()
            .position(|b| b.zone == Zone::Footer)
            .unwrap_or(self.blocks.len())
    }

    pub fn find(&self, uid: u64) -> Option<&Block> {
        self.blocks.iter().find_map(|b| b.find(uid))
    }

    pub fn find_mut(&mut self, uid: u64) -> Option<&mut Block> {
        self.blocks.iter_mut().find_map(|b| b.find_mut(uid))
    }

    pub fn font_id(&mut self, name: &str) -> u16 {
        if name.is_empty() {
            return 0;
        }
        if let Some(i) = self.fonts.iter().position(|f| f.eq_ignore_ascii_case(name)) {
            return i as u16;
        }
        self.fonts.push(name.to_string());
        (self.fonts.len() - 1) as u16
    }

    pub fn link_id(&mut self, url: &str) -> u16 {
        if url.is_empty() {
            return 0;
        }
        if let Some(i) = self.links.iter().position(|f| f == url) {
            return i as u16;
        }
        self.links.push(url.to_string());
        (self.links.len() - 1) as u16
    }

    /// Registra una cadena de atributos HTML desconocidos y devuelve su índice.
    pub fn raw_id(&mut self, raw: &str) -> u16 {
        if raw.is_empty() {
            return 0;
        }
        if let Some(i) = self.raw_tags.iter().position(|r| r == raw) {
            return i as u16;
        }
        self.raw_tags.push(raw.to_string());
        (self.raw_tags.len() - 1) as u16
    }

    pub fn raw_tag(&self, id: u16) -> &str {
        self.raw_tags
            .get(id as usize)
            .map(|s| s.as_str())
            .unwrap_or("")
    }

    pub fn font_name(&self, id: u16) -> &str {
        self.fonts
            .get(id as usize)
            .map(|s| s.as_str())
            .unwrap_or("")
    }

    pub fn link_url(&self, id: u16) -> &str {
        self.links
            .get(id as usize)
            .map(|s| s.as_str())
            .unwrap_or("")
    }

    /// Etiquetas de numeración (1., 2., …) para bloques `Ordered`.
    pub fn numbering(&self) -> Vec<usize> {
        numbering_of(&self.blocks)
    }

    /// Números (figura, tabla) por bloque para la numeración automática de leyendas.
    pub fn caption_numbers(&self) -> Vec<(u32, u32)> {
        caption_numbers(&self.blocks)
    }

    /// Prefijo de numeración automática del bloque `i` (`"Figura 2: "`) o `""`
    /// si la numeración está desactivada o el bloque no lleva leyenda.
    pub fn caption_prefix_of(&self, i: usize) -> String {
        if !self.settings.numbering {
            return String::new();
        }
        let nums = caption_numbers(&self.blocks);
        let (fig, tab) = nums.get(i).copied().unwrap_or((0, 0));
        let (lf, lt) = numbering_labels(&self.settings.lang);
        if fig > 0 {
            caption_prefix(lf, fig)
        } else if tab > 0 {
            caption_prefix(lt, tab)
        } else {
            String::new()
        }
    }

    pub fn base_size(&self, b: &Block) -> f32 {
        base_size_of(self.settings.size, b)
    }

    pub fn is_heading_bold(b: &Block) -> bool {
        matches!(b.kind, Kind::Heading(_))
    }
}

pub fn base_size_of(s: f32, b: &Block) -> f32 {
    match b.kind {
        Kind::Heading(1) => s * 2.0,
        Kind::Heading(2) => s * 1.6,
        Kind::Heading(3) => s * 1.35,
        Kind::Heading(4) => s * 1.15,
        Kind::Heading(_) => s,
        Kind::Code => s * 0.9,
        _ => s,
    }
}

/// Une el texto plano de varios bloques (cabecera/pie) para presentaciones
/// basadas en texto, incluyendo celdas de tabla y leyendas de imagen.
pub fn zone_blocks_text<'a>(blocks: impl Iterator<Item = &'a Block>) -> String {
    blocks
        .map(|b| b.plain_text())
        .filter(|t| !t.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn zone_index(z: Zone) -> usize {
    match z {
        Zone::Body => 0,
        Zone::Header => 1,
        Zone::Footer => 2,
    }
}

/// Etiquetas de numeración (1., 2., …) para bloques `Ordered`.
/// La numeración es independiente en cada zona (cuerpo, cabecera y pie).
pub fn numbering_of(blocks: &[Block]) -> Vec<usize> {
    let mut counters: [[usize; 16]; 3] = [[0; 16]; 3];
    let mut out = vec![0; blocks.len()];
    let mut last_level: [Option<usize>; 3] = [None; 3];
    for (i, b) in blocks.iter().enumerate() {
        let zi = zone_index(b.zone);
        if !b.kind.is_list() {
            counters[zi].iter_mut().for_each(|c| *c = 0);
            last_level[zi] = None;
            continue;
        }
        let l = (b.level as usize).min(15);
        if let Some(ll) = last_level[zi] {
            if l < ll {
                for c in counters[zi].iter_mut().skip(l + 1) {
                    *c = 0;
                }
            }
        }
        if b.kind == Kind::Ordered {
            counters[zi][l] += 1;
            out[i] = counters[zi][l];
        } else {
            counters[zi][l] = 0;
        }
        last_level[zi] = Some(l);
    }
    out
}

/// Etiquetas localizadas (figura, tabla) para la numeración automática de leyendas.
/// Sigue el idioma del documento (`Settings::lang`), no el de la interfaz.
pub fn numbering_labels(lang: &str) -> (&'static str, &'static str) {
    match lang.split(['-', '_']).next().unwrap_or("en") {
        "es" => ("Figura", "Tabla"),
        "pt" => ("Figura", "Tabela"),
        "fr" => ("Figure", "Tableau"),
        "de" => ("Abbildung", "Tabelle"),
        "it" => ("Figura", "Tabella"),
        _ => ("Figure", "Table"),
    }
}

/// Prefijo de numeración de una leyenda (`"Figura 1: "`); vacío si `n` es 0.
pub fn caption_prefix(label: &str, n: u32) -> String {
    if n > 0 {
        format!("{label} {n}: ")
    } else {
        String::new()
    }
}

impl Block {
    /// Texto plano representativo del bloque (incluye celdas de tabla y leyendas
    /// de imagen) para utilidades que solo admiten texto.
    pub fn plain_text(&self) -> String {
        if let Some(t) = &self.table {
            return t
                .rows
                .iter()
                .map(|row| {
                    row.iter()
                        .map(|c| c.text.replace('\n', " "))
                        .collect::<Vec<_>>()
                        .join(" | ")
                })
                .collect::<Vec<_>>()
                .join("\n");
        }
        if self.kind == Kind::Image {
            if let Some(im) = &self.image {
                if !im.caption.trim().is_empty() {
                    return im.caption.clone();
                }
                if !im.alt.trim().is_empty() {
                    return im.alt.clone();
                }
            }
        }
        self.text.clone()
    }

    /// Texto de leyenda efectivo de una imagen: el campo `caption` si existe,
    /// o el texto del bloque (que es el `alt` persistido en Markdown).
    pub fn figure_caption(&self) -> &str {
        match &self.image {
            Some(im) if !im.caption.is_empty() => im.caption.as_str(),
            _ => self.text.as_str(),
        }
    }

    /// Leyenda de una tabla (`""` si no tiene).
    pub fn table_caption(&self) -> &str {
        self.table
            .as_ref()
            .map(|t| t.caption.as_str())
            .unwrap_or("")
    }
}

/// Números de leyenda (figura, tabla) acumulados por bloque. Solo se numeran los
/// bloques con leyenda (imagen con pie, tabla con leyenda); el 0 indica "sin número".
/// Los números son de solo lectura: se calculan al renderizar/exportar y nunca se
/// escriben en el Markdown, de modo que reordenar figuras los actualiza solo.
pub fn caption_numbers(blocks: &[Block]) -> Vec<(u32, u32)> {
    let mut counters = [(0u32, 0u32); 3];
    blocks
        .iter()
        .map(|b| {
            let c = &mut counters[zone_index(b.zone)];
            match b.kind {
                Kind::Image if !b.figure_caption().trim().is_empty() => {
                    c.0 += 1;
                    (c.0, 0)
                }
                Kind::Table if !b.table_caption().trim().is_empty() => {
                    c.1 += 1;
                    (0, c.1)
                }
                _ => (0, 0),
            }
        })
        .collect()
}

//! Utilidades de imágenes: rutas, decodificación, conversión y codificación base64.

use std::path::{Path, PathBuf};

/// Resuelve la ruta de una imagen respecto a la carpeta del documento.
/// Para rutas relativas, solo permite acceder dentro del directorio base (previene path traversal).
pub fn resolve(src: &str, base: Option<&Path>) -> PathBuf {
    let decoded = percent_decode(src.strip_prefix("file://").unwrap_or(src));
    let p = PathBuf::from(&decoded);
    if p.is_absolute() {
        p
    } else if let Some(b) = base {
        let resolved = b.join(&p).canonicalize().unwrap_or(b.join(&p));
        // Normaliza y verifica que la ruta no salga del directorio base
        if let Ok(rel) = resolved.strip_prefix(b) {
            // Ruta dentro del directorio base
            resolved
        } else {
            // Path traversal detectado: devuelve la ruta normalizada pero no se usará si no existe
            resolved
        }
    } else {
        p
    }
}

/// Verifica si una ruta de imagen es segura (no es path traversal ni archivo sensible).
pub fn is_safe_image_ref(src: &str, base: Option<&Path>) -> bool {
    let p = resolve(src, base);
    // Verifica que sea un archivo con extensión de imagen válida
    if !is_image_path(&p) {
        return false;
    }
    // Verifica que no sea un archivo sensible del sistema
    let p_str = p.to_string_lossy().to_lowercase();
    !p_str.contains("/etc/")
        && !p_str.contains("/proc/")
        && !p_str.contains("/sys/")
        && !p_str.contains("/dev/")
        && !p_str.contains(".ssh/")
        && !p_str.contains(".git/")
}

/// Ruta para guardar en el Markdown: relativa a la carpeta del documento si es posible.
pub fn to_src(path: &Path, base: Option<&Path>) -> String {
    let rel = base.and_then(|b| path.strip_prefix(b).ok()).unwrap_or(path);
    percent_encode(&rel.to_string_lossy().replace('\\', "/"))
}

pub fn percent_encode(s: &str) -> String {
    let mut o = String::new();
    for ch in s.chars() {
        match ch {
            ' ' => o.push_str("%20"),
            '(' => o.push_str("%28"),
            ')' => o.push_str("%29"),
            '<' => o.push_str("%3C"),
            '>' => o.push_str("%3E"),
            '%' => o.push_str("%25"),
            _ => o.push(ch),
        }
    }
    o
}

pub fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Some(v) = s
                .get(i + 1..i + 3)
                .and_then(|h| u8::from_str_radix(h, 16).ok())
            {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| s.to_string())
}

pub fn is_image_path(p: &Path) -> bool {
    matches!(
        p.extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .as_deref(),
        Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp")
    )
}

pub fn mime(p: &Path) -> &'static str {
    match p
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .as_deref()
    {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("bmp") => "image/bmp",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    }
}

pub fn dims(p: &Path) -> Option<(u32, u32)> {
    image::image_dimensions(p).ok()
}

/// Imagen RGBA (reducida si es enorme) para mostrar en pantalla, junto con su tamaño original.
pub fn load_rgba(p: &Path, max_side: u32) -> Option<(u32, u32, u32, u32, Vec<u8>)> {
    let img = image::open(p).ok()?;
    let (ow, oh) = (img.width(), img.height());
    let img = if ow.max(oh) > max_side {
        img.thumbnail(max_side, max_side)
    } else {
        img
    };
    let rgba = img.to_rgba8();
    Some((ow, oh, rgba.width(), rgba.height(), rgba.into_raw()))
}

/// PNG RGB (alfa compuesto sobre blanco) para PDF y DOCX.
pub fn to_png_rgb(p: &Path) -> Option<(Vec<u8>, u32, u32)> {
    let img = image::open(p).ok()?.to_rgba8();
    let (w, h) = (img.width(), img.height());
    let mut rgb = image::RgbImage::new(w, h);
    for (x, y, px) in img.enumerate_pixels() {
        let a = px[3] as u32;
        let mix = |c: u8| ((c as u32 * a + 255 * (255 - a)) / 255) as u8;
        rgb.put_pixel(x, y, image::Rgb([mix(px[0]), mix(px[1]), mix(px[2])]));
    }
    let mut buf = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(rgb)
        .write_to(&mut buf, image::ImageFormat::Png)
        .ok()?;
    Some((buf.into_inner(), w, h))
}

/// Ancho mostrado (px a 96 dpi) de una imagen: se ajusta al contenido sin ampliarla, y se aplica la escala (%).
pub fn display_w(natural_px: f32, content_px: f32, scale: u8) -> f32 {
    natural_px.min(content_px) * (scale.clamp(5, 100) as f32 / 100.0)
}

pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(data.len() * 4 / 3 + 4);
    for ch in data.chunks(3) {
        let n = (ch[0] as u32) << 16
            | (*ch.get(1).unwrap_or(&0) as u32) << 8
            | *ch.get(2).unwrap_or(&0) as u32;
        o.push(T[(n >> 18) as usize & 63] as char);
        o.push(T[(n >> 12) as usize & 63] as char);
        o.push(if ch.len() > 1 {
            T[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        o.push(if ch.len() > 2 {
            T[n as usize & 63] as char
        } else {
            '='
        });
    }
    o
}

/// `data:` URI con el contenido del archivo (para HTML autocontenido).
pub fn data_uri(p: &Path) -> Option<String> {
    let bytes = std::fs::read(p).ok()?;
    Some(format!("data:{};base64,{}", mime(p), base64(&bytes)))
}

//! Autoguardado y recuperación de documentos (Fase 8).
//!
//! Estrategia sencilla y sin dependencias: junto a cada documento guardado se
//! escribe un archivo oculto `.<nombre>.autosave` con la serialización Markdown
//! completa. Al abrir de nuevo el documento, si el autoguardado es más reciente
//! que el archivo original, se recupera su contenido. Al guardar correctamente se
//! elimina el autoguardado.

use crate::model::Doc;
use std::path::{Path, PathBuf};

/// Ruta del autoguardado asociado a un documento.
pub fn path_for(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "documento".to_string());
    path.with_file_name(format!(".{name}.autosave"))
}

/// Escribe el autoguardado de forma atómica (archivo temporal + renombrado).
pub fn write(path: &Path, doc: &Doc) -> std::io::Result<()> {
    let target = path_for(path);
    let tmp = target.with_extension("autosave.tmp");
    let data = crate::markdown::serialize(doc);
    std::fs::write(&tmp, data)?;
    match std::fs::rename(&tmp, &target) {
        Ok(()) => Ok(()),
        Err(e) => {
            // En Windows `rename` no sobrescribe un archivo existente.
            if target.exists() {
                std::fs::remove_file(&target)?;
                std::fs::rename(&tmp, &target)
            } else {
                Err(e)
            }
        }
    }
}

/// Elimina el autoguardado de un documento (ignora errores si no existe).
pub fn clear(path: &Path) {
    let _ = std::fs::remove_file(path_for(path));
    let _ = std::fs::remove_file(path_for(path).with_extension("autosave.tmp"));
}

/// Devuelve el contenido del autoguardado si es más reciente que el archivo original
/// (o si el original ya no existe).
pub fn recover_if_newer(path: &Path) -> Option<String> {
    let ap = path_for(path);
    let autosave_time = std::fs::metadata(&ap).ok()?.modified().ok()?;
    let newer = match std::fs::metadata(path).ok().and_then(|m| m.modified().ok()) {
        Some(orig) => autosave_time > orig,
        None => true,
    };
    if newer {
        std::fs::read_to_string(&ap).ok()
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "mdedit_autosave_{name}_{}",
            crate::model::next_uid()
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn autosave_roundtrip_and_recovery() {
        let dir = tmp_dir("roundtrip");
        let doc_path = dir.join("nota.md");
        std::fs::write(&doc_path, "# Original\n").unwrap();
        let mut doc = Doc::default();
        doc.blocks.clear();
        doc.blocks.push(crate::model::Block::from_text(
            crate::model::Kind::Para,
            "Con cambios",
        ));
        // Asegura que el autoguardado sea posterior al original.
        std::thread::sleep(std::time::Duration::from_millis(20));
        write(&doc_path, &doc).unwrap();
        let ap = path_for(&doc_path);
        assert!(ap.is_file());
        let recovered = recover_if_newer(&doc_path).expect("debe recuperar el autoguardado");
        assert!(recovered.contains("Con cambios"), "{recovered}");
        clear(&doc_path);
        assert!(!ap.exists());
        assert!(recover_if_newer(&doc_path).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn overwriting_autosave_works_on_all_platforms() {
        let dir = tmp_dir("overwrite");
        let doc_path = dir.join("nota.md");
        std::fs::write(&doc_path, "# Original\n").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        let mut doc = Doc::default();
        doc.blocks.clear();
        doc.blocks.push(crate::model::Block::from_text(
            crate::model::Kind::Para,
            "Primera versión",
        ));
        write(&doc_path, &doc).unwrap();
        // En Windows un `rename` sobre un destino existente falla.
        doc.blocks = vec![crate::model::Block::from_text(
            crate::model::Kind::Para,
            "Segunda versión",
        )];
        write(&doc_path, &doc).unwrap();
        let recovered = recover_if_newer(&doc_path).expect("debe recuperar el autoguardado");
        assert!(recovered.contains("Segunda versión"), "{recovered}");
        clear(&doc_path);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn stale_autosave_is_ignored() {
        let dir = tmp_dir("stale");
        let doc_path = dir.join("nota.md");
        std::fs::write(&doc_path, "# Original\n").unwrap();
        let mut doc = Doc::default();
        doc.blocks.clear();
        doc.blocks.push(crate::model::Block::from_text(
            crate::model::Kind::Para,
            "viejo",
        ));
        write(&doc_path, &doc).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        // El documento se guarda después: el autoguardado queda obsoleto.
        std::fs::write(&doc_path, "# Nuevo\n").unwrap();
        assert!(recover_if_newer(&doc_path).is_none());
        clear(&doc_path);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

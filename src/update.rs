//! Comprobación de actualizaciones desde GitHub Releases.
//!
//! Funciona igual en todos los formatos de distribución (instalador `.run`,
//! `.rpm`, `.AppImage`, instalador de Windows y `.dmg` de macOS) porque consulta
//! directamente la API pública de GitHub y no depende del gestor de paquetes.

use std::time::Duration;

const RELEASES_URL: &str =
    "https://api.github.com/repos/ivanimatrix/rustdown-edit/releases/latest";
const USER_AGENT: &str = concat!("rustdown-edit/", env!("CARGO_PKG_VERSION"));

/// Datos de una release publicada en GitHub.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub version: String,
    pub tag: String,
    pub url: String,
    pub notes: String,
}

/// Resultado de comparar la versión instalada con la última publicada.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckResult {
    UpToDate { latest: String },
    UpdateAvailable { current: String, release: ReleaseInfo },
}

/// Interpreta el JSON de `releases/latest` de GitHub.
pub fn parse_release_json(body: &str) -> Result<ReleaseInfo, String> {
    let v: serde_json::Value =
        serde_json::from_str(body).map_err(|e| format!("JSON no válido: {e}"))?;
    let tag = v
        .get("tag_name")
        .and_then(|x| x.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "La respuesta no contiene tag_name".to_string())?;
    let version = normalize_version(&tag);
    if version.is_empty() {
        return Err("Etiqueta de versión vacía".to_string());
    }
    let url = v
        .get("html_url")
        .and_then(|x| x.as_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            format!("https://github.com/ivanimatrix/rustdown-edit/releases/tag/{tag}")
        });
    let notes = v
        .get("body")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    Ok(ReleaseInfo {
        version,
        tag,
        url,
        notes,
    })
}

/// Normaliza una etiqueta o versión: quita espacios y prefijo `v`/`V`.
pub fn normalize_version(s: &str) -> String {
    let t = s.trim();
    let t = t.strip_prefix('v').or_else(|| t.strip_prefix('V')).unwrap_or(t);
    t.trim().to_string()
}

fn parse_version(s: &str) -> (Vec<u64>, Option<String>) {
    let s = normalize_version(s);
    // Separa sufijo de pre-release/build: 0.1.2-rc.1+abc
    let main_and_pre = s.split('+').next().unwrap_or("");
    let (core, pre) = match main_and_pre.split_once('-') {
        Some((a, b)) => (a, Some(b.to_string())),
        None => (main_and_pre, None),
    };
    let nums = core
        .split('.')
        .map(|p| p.trim().parse::<u64>().unwrap_or(0))
        .collect::<Vec<_>>();
    (nums, pre)
}

/// ¿`latest` es una versión más reciente que `current`?
pub fn is_newer(latest: &str, current: &str) -> bool {
    let (a, apre) = parse_version(latest);
    let (b, bpre) = parse_version(current);
    let n = a.len().max(b.len());
    for i in 0..n {
        let x = *a.get(i).unwrap_or(&0);
        let y = *b.get(i).unwrap_or(&0);
        if x != y {
            return x > y;
        }
    }
    // Misma versión numérica: una release final es más nueva que una pre-release.
    match (apre, bpre) {
        (None, Some(_)) => true,
        (Some(_), None) => false,
        _ => false,
    }
}

/// Comprueba la última release publicada comparándola con `current`.
pub fn check_latest(current: &str) -> Result<CheckResult, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(6))
        .timeout_read(Duration::from_secs(8))
        .user_agent(USER_AGENT)
        .build();
    let resp = agent
        .get(RELEASES_URL)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| e.to_string())?;
    let body = resp
        .into_string()
        .map_err(|e| format!("No se pudo leer la respuesta: {e}"))?;
    let release = parse_release_json(&body)?;
    if is_newer(&release.version, current) {
        Ok(CheckResult::UpdateAvailable {
            current: normalize_version(current),
            release,
        })
    } else {
        Ok(CheckResult::UpToDate {
            latest: release.version,
        })
    }
}

/// Abre una URL en el navegador del sistema (Linux, Windows y macOS).
pub fn open_url(url: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = std::process::Command::new("cmd");
        c.args(["/C", "start", "", url]);
        c
    };
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = std::process::Command::new("open");
        c.arg(url);
        c
    };
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let mut cmd = {
        let mut c = std::process::Command::new("xdg-open");
        c.arg(url);
        c
    };
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| format!("No se pudo abrir el navegador: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions() {
        assert!(is_newer("0.1.2", "0.1.1"));
        assert!(is_newer("v0.2.0", "0.1.9"));
        assert!(is_newer("1.0", "0.99.99"));
        assert!(!is_newer("0.1.1", "0.1.1"));
        assert!(!is_newer("v0.1.1", "0.1.2"));
        assert!(is_newer("0.1.10", "0.1.9"));
        assert!(!is_newer("0.1.9", "0.1.10"));
        assert!(is_newer("0.1.2", "0.1.2-rc.1"));
        assert!(!is_newer("0.1.2-rc.1", "0.1.2"));
    }

    #[test]
    fn parses_release_json() {
        let body = r#"{
            "tag_name": "v0.1.2",
            "html_url": "https://github.com/ivanimatrix/rustdown-edit/releases/tag/v0.1.2",
            "body": "Notas de la versión"
        }"#;
        let r = parse_release_json(body).unwrap();
        assert_eq!(r.version, "0.1.2");
        assert_eq!(r.tag, "v0.1.2");
        assert_eq!(r.notes, "Notas de la versión");
        assert!(r.url.ends_with("/v0.1.2"));
        assert!(parse_release_json("{}").is_err());
    }

    #[test]
    fn classifies_result() {
        let body = r#"{"tag_name":"v9.9.9","html_url":"https://example.invalid/r"}"#;
        let r = parse_release_json(body).unwrap();
        assert!(is_newer(&r.version, "0.1.2"));
        let body2 = r#"{"tag_name":"v0.1.1","html_url":"https://example.invalid/r"}"#;
        let r2 = parse_release_json(body2).unwrap();
        assert!(!is_newer(&r2.version, "0.1.2"));
    }
}

//! OTA v1: un manifest JSON per canale e un repository apk firmato.
//! Il manifest dice qual è l'ultima versione; l'installazione la fa apk
//! tramite l'helper privilegiato.

use serde::Deserialize;
use std::fs;

pub const DEFAULT_MANIFEST: &str = "https://cheipstudio-cmyk.github.io/cheip-os/ota/stable/manifest.json";
pub const GTOLTE_RELEASE_API: &str = "https://api.github.com/repos/vinhquach-tofu/cheip-os-sm-t295/releases/tags/gtolte-dev";
pub const GTOLTE_SHA_URL: &str = "https://github.com/vinhquach-tofu/cheip-os-sm-t295/releases/download/gtolte-dev/cheip-shell-aarch64-skia.sha256";
pub const GTOLTE_CHANGELOG_URL: &str = "https://github.com/vinhquach-tofu/cheip-os-sm-t295/releases/download/gtolte-dev/gtolte-changelog.txt";

#[derive(Debug, Clone)]
pub struct GtolteUpdate {
    pub tag: String,
    pub updated_at: String,
    pub sha256: String,
    pub notes: String,
    pub available: bool,
}

/// True on Samsung Galaxy Tab A 8.0 (2019) LTE/Wi-Fi (SM-T295 / SM-T290)
pub fn is_gtolte_device() -> bool {
    if std::path::Path::new("/etc/cheip/ota-gtolte").exists() {
        return true;
    }
    let compat = fs::read("/proc/device-tree/compatible").unwrap_or_default();
    let s = String::from_utf8_lossy(&compat);
    s.contains("samsung,gtolte") || s.contains("samsung,gtowifi")
}

/// Installed SM-T295 shell sha256 (stored by OTA or computed from /usr/bin/cheip-shell)
pub fn local_gtolte_sha() -> String {
    if let Ok(s) = fs::read_to_string("/var/lib/cheip/gtolte-shell.sha256") {
        let t = s.split_whitespace().next().unwrap_or("").trim().to_lowercase();
        if t.len() == 64 {
            return t;
        }
    }
    String::new()
}

/// Parse optional GitHub release JSON + `.sha256` + changelog text into a GtolteUpdate summary
pub fn parse_gtolte_release(rel_json: &str, sha_text: &str, local_sha: &str, changelog_text: &str) -> Result<GtolteUpdate, String> {
    let mut tag = "gtolte-dev".to_string();
    let mut updated_at = String::new();
    let mut body_fallback = String::new();
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(rel_json) {
        if let Some(t) = v["tag_name"].as_str() {
            tag = t.to_string();
        }
        updated_at = v["published_at"].as_str().unwrap_or("").to_string();
        if let Some(arr) = v["assets"].as_array() {
            if let Some(a) = arr.iter().find(|a| a["name"].as_str() == Some("cheip-shell-aarch64-skia")) {
                if let Some(u) = a["updated_at"].as_str() {
                    updated_at = u.to_string();
                }
            }
        }
        if let Some(b) = v["body"].as_str() {
            let bullets: Vec<&str> = b.lines().map(str::trim).filter(|l| l.starts_with('-') || l.starts_with('•') || l.starts_with('*')).take(6).collect();
            if !bullets.is_empty() {
                body_fallback = bullets.join("\n");
            }
        }
    }
    let sha256 = sha_text.split_whitespace().next().unwrap_or("").trim().to_lowercase();
    if sha256.len() != 64 || !sha256.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("Invalid remote sha256".into());
    }
    let date_short = updated_at.get(0..10).unwrap_or("");
    let short_sha = &sha256[..8];
    let available = local_sha.is_empty() || local_sha != sha256;
    let header = if date_short.is_empty() {
        format!("SM-T295 gtolte-dev ({short_sha})")
    } else {
        format!("SM-T295 gtolte-dev ({date_short} · {short_sha})")
    };
    let raw_log = if !changelog_text.trim().is_empty() { changelog_text.trim() } else { body_fallback.trim() };
    let notes = if raw_log.is_empty() {
        header
    } else {
        let mut lines: Vec<&str> = raw_log.lines().map(str::trim).filter(|l| !l.is_empty()).take(8).collect();
        let joined = lines.join("\n");
        let clipped: String = joined.chars().take(650).collect();
        lines.clear();
        format!("{header}\n\n{clipped}")
    };
    Ok(GtolteUpdate {
        tag,
        updated_at,
        sha256,
        notes,
        available,
    })
}

#[cfg(feature = "native")]
pub fn fetch_gtolte() -> Result<GtolteUpdate, String> {
    let sha = ureq::get(GTOLTE_SHA_URL)
        .set("User-Agent", "CheipOS-gtolte")
        .timeout(std::time::Duration::from_secs(15))
        .call()
        .map_err(|e| e.to_string())?
        .into_string()
        .map_err(|e| e.to_string())?;
    let changelog = ureq::get(GTOLTE_CHANGELOG_URL)
        .set("User-Agent", "CheipOS-gtolte")
        .timeout(std::time::Duration::from_secs(10))
        .call()
        .ok()
        .and_then(|r| r.into_string().ok())
        .unwrap_or_default();
    // Release metadata API is best-effort (avoids failing on unauthenticated API rate limits)
    let rel = ureq::get(GTOLTE_RELEASE_API)
        .set("User-Agent", "CheipOS-gtolte")
        .timeout(std::time::Duration::from_secs(10))
        .call()
        .ok()
        .and_then(|r| r.into_string().ok())
        .unwrap_or_default();
    parse_gtolte_release(&rel, &sha, &local_gtolte_sha(), &changelog)
}

#[cfg(not(feature = "native"))]
pub fn fetch_gtolte() -> Result<GtolteUpdate, String> {
    Err("offline".into())
}

#[derive(Deserialize, Debug, Clone)]
pub struct Manifest {
    pub version: String,
    #[serde(default)]
    pub notes: String,
    /// Modelli supportati da questa release (compatible del device tree). Vuoto = tutti
    #[serde(default)]
    pub devices: Vec<String>,
    /// Versions and notes of the Cheip apps in this release (apps.json)
    #[serde(default)]
    pub apps: serde_json::Value,
    /// "apps": this release only brings new versions of Cheip apps. The
    /// phone shows them one by one in the Store (no "System update"), and
    /// after installing only the interface starts again, not the phone
    #[serde(default)]
    pub kind: String,
}

#[derive(Deserialize)]
struct Config {
    manifest: String,
}

/// "stable" (everyone) or "test" (new builds, tried first): /etc/cheip/channel
pub fn channel() -> String {
    match fs::read_to_string("/etc/cheip/channel").map(|s| s.trim().to_string()) {
        Ok(c) if c == "test" => c,
        _ => "stable".into(),
    }
}

pub fn manifest_url() -> String {
    fs::read_to_string("/etc/cheip/update.json")
        .ok()
        .and_then(|s| serde_json::from_str::<Config>(&s).ok())
        .map(|c| c.manifest)
        .unwrap_or_else(|| DEFAULT_MANIFEST.replace("/ota/stable/", &format!("/ota/{}/", channel())))
}

#[cfg(not(feature = "native"))]
pub fn fetch(_url: &str) -> Result<Manifest, String> {
    Err("offline".into())
}

#[cfg(feature = "native")]
pub fn fetch(url: &str) -> Result<Manifest, String> {
    ureq::get(url)
        .timeout(std::time::Duration::from_secs(15))
        .call()
        .map_err(|e| e.to_string())?
        .into_json::<Manifest>()
        .map_err(|e| e.to_string())
}

fn parts(v: &str) -> Vec<u64> {
    v.trim_start_matches('v')
        .split(|c: char| c == '.' || c == '-')
        .map(|p| p.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0))
        .collect()
}

/// true se `remote` è più recente di `local`
pub fn is_newer(remote: &str, local: &str) -> bool {
    let (r, l) = (parts(remote), parts(local));
    for i in 0..r.len().max(l.len()) {
        let (a, b) = (*r.get(i).unwrap_or(&0), *l.get(i).unwrap_or(&0));
        if a != b {
            return a > b;
        }
    }
    false
}

/// Il telefono è tra quelli supportati dal manifest?
pub fn supports_device(m: &Manifest) -> bool {
    if m.devices.is_empty() {
        return true;
    }
    let compat = fs::read("/proc/device-tree/compatible").unwrap_or_default();
    let list: Vec<String> = compat
        .split(|b| *b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).to_string())
        .collect();
    // Sul PC non c'è device tree: lasciamo passare
    list.is_empty() || m.devices.iter().any(|d| list.contains(d))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert!(is_newer("0.1.1", "0.1.0"));
        assert!(is_newer("0.2", "0.1.9"));
        assert!(is_newer("v1.0.0", "0.9.9"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.1.1"));
        assert!(!is_newer("0.1", "0.1.0"));
    }

    #[test]
    fn manifest_parse() {
        let m: Manifest = serde_json::from_str(r#"{"version":"0.1.1","notes":"Fix","devices":[]}"#).unwrap();
        assert_eq!(m.version, "0.1.1");
        assert!(supports_device(&m));
    }

    #[test]
    fn gtolte_release_sha_compare() {
        let rel = r#"{"tag_name":"gtolte-dev","assets":[{"name":"cheip-shell-aarch64-skia","updated_at":"2026-12-18T18:00:00Z"}]}"#;
        let sha = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  cheip-shell-aarch64-skia\n";
        let log = "• Fix 4G LTE modem & voice\n• Deep standby battery fix\n";
        let up = parse_gtolte_release(rel, sha, "", log).unwrap();
        assert!(up.available);
        assert!(up.notes.contains("2026-12-18"));
        assert!(up.notes.contains("Fix 4G LTE modem"));
        let same = parse_gtolte_release(rel, sha, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", log).unwrap();
        assert!(!same.available);
    }
}

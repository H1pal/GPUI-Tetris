//! Update notification backed by GitHub Releases.
//!
//! Sparkle-style self-updating needs Developer ID signing and notarization,
//! which the ad-hoc release build does not have yet. Instead the app asks the
//! public Releases API for the latest tag and points the user at the release
//! page, keeping downloads and app replacement manual.

use std::process::Command;
use std::time::Duration;

use serde::Deserialize;

/// Current client version, taken from `Cargo.toml` at compile time.
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASES_API_URL: &str = "https://api.github.com/repos/H1pal/GPUI-Tetris/releases/latest";
pub const RELEASES_PAGE_URL: &str = "https://github.com/H1pal/GPUI-Tetris/releases";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    /// Normalized version without the `v` prefix, e.g. `0.2.0`.
    pub version: String,
    /// Raw tag name from GitHub, e.g. `v0.2.0`.
    pub tag: String,
    /// Release page to open in the browser.
    pub url: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum UpdateStatus {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available(ReleaseInfo),
    Failed(String),
}

impl UpdateStatus {
    /// Settings-row label describing the current check state.
    pub fn settings_label(&self, current: &str, skipped_version: &str) -> String {
        match self {
            UpdateStatus::Idle => format!("v{current} (click to check)"),
            UpdateStatus::Checking => "Checking...".to_string(),
            UpdateStatus::UpToDate => format!("v{current} is up to date"),
            UpdateStatus::Available(release) if release.version == skipped_version => {
                format!("v{} available (skipped)", release.version)
            }
            UpdateStatus::Available(release) => format!("v{} available", release.version),
            UpdateStatus::Failed(error) => format!("check failed: {error}"),
        }
    }

    /// Release to show in the menu banner, if any.
    pub fn banner_release(&self, skipped_version: &str) -> Option<&ReleaseInfo> {
        match self {
            UpdateStatus::Available(release) if release.version != skipped_version => Some(release),
            _ => None,
        }
    }
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: String,
    #[serde(default)]
    html_url: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
}

pub fn parse_release(json: &str) -> Result<ReleaseInfo, String> {
    let release: GitHubRelease =
        serde_json::from_str(json).map_err(|error| format!("invalid release response: {error}"))?;
    if release.draft || release.prerelease {
        return Err("latest release is a draft or prerelease".to_string());
    }
    let tag = release.tag_name.trim().to_string();
    let version =
        normalize_version(&tag).ok_or_else(|| format!("unexpected release tag: {tag:?}"))?;
    let url = release
        .html_url
        .map(|url| url.trim().to_string())
        .filter(|url| !url.is_empty())
        .unwrap_or_else(|| RELEASES_PAGE_URL.to_string());
    Ok(ReleaseInfo { version, tag, url })
}

pub fn fetch_latest_release() -> Result<ReleaseInfo, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout_read(Duration::from_secs(5))
        .build();
    let response = agent
        .get(RELEASES_API_URL)
        .set(
            "User-Agent",
            concat!("gpui-tetris/", env!("CARGO_PKG_VERSION")),
        )
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|error| format!("update check failed: {error}"))?;
    let body = response
        .into_string()
        .map_err(|error| format!("invalid release response: {error}"))?;
    parse_release(&body)
}

/// True when `latest` is a strictly higher version than `current`.
pub fn is_newer(latest: &str, current: &str) -> bool {
    let (Some(latest), Some(current)) = (parse_version(latest), parse_version(current)) else {
        return false;
    };
    let length = latest.len().max(current.len());
    for index in 0..length {
        let left = latest.get(index).copied().unwrap_or(0);
        let right = current.get(index).copied().unwrap_or(0);
        if left != right {
            return left > right;
        }
    }
    false
}

fn normalize_version(raw: &str) -> Option<String> {
    let parts = parse_version(raw)?;
    let normalized = parts
        .iter()
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join(".");
    Some(normalized)
}

fn parse_version(raw: &str) -> Option<Vec<u64>> {
    let trimmed = raw.trim();
    let trimmed = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    let core = trimmed.split(['-', '+']).next()?;
    let parts = core
        .split('.')
        .map(|part| part.trim().parse::<u64>().ok())
        .collect::<Option<Vec<_>>>()?;
    if parts.is_empty() || parts.len() > 4 {
        return None;
    }
    Some(parts)
}

/// Opens a release page in the system browser. Only http(s) URLs are allowed.
pub fn open_url(url: &str) -> Result<(), String> {
    let url = url.trim();
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(format!("refusing to open non-http(s) URL: {url}"));
    }
    #[cfg(target_os = "macos")]
    let mut command = Command::new("open");
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut command = Command::new("cmd");
        command.args(["/C", "start", ""]);
        command
    };
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let mut command = Command::new("xdg-open");
    command.arg(url);
    command
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("failed to open {url}: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(version: &str) -> ReleaseInfo {
        ReleaseInfo {
            version: version.to_string(),
            tag: format!("v{version}"),
            url: format!("{RELEASES_PAGE_URL}/tag/v{version}"),
        }
    }

    #[test]
    fn parses_release_tag_and_url() {
        let json = r#"{
            "tag_name": "v0.2.0",
            "html_url": "https://github.com/H1pal/GPUI-Tetris/releases/tag/v0.2.0",
            "draft": false,
            "prerelease": false
        }"#;
        let parsed = parse_release(json).unwrap();
        assert_eq!(parsed.version, "0.2.0");
        assert_eq!(parsed.tag, "v0.2.0");
        assert_eq!(
            parsed.url,
            "https://github.com/H1pal/GPUI-Tetris/releases/tag/v0.2.0"
        );
    }

    #[test]
    fn release_without_html_url_falls_back_to_releases_page() {
        let parsed = parse_release(r#"{"tag_name":"0.2.0"}"#).unwrap();
        assert_eq!(parsed.version, "0.2.0");
        assert_eq!(parsed.url, RELEASES_PAGE_URL);
    }

    #[test]
    fn draft_prerelease_and_broken_payloads_are_rejected() {
        assert!(parse_release(r#"{"tag_name":"v0.2.0","draft":true}"#).is_err());
        assert!(parse_release(r#"{"tag_name":"v0.2.0","prerelease":true}"#).is_err());
        assert!(parse_release(r#"{"tag_name":"nightly"}"#).is_err());
        assert!(parse_release(r#"{"tag_name":"1.2.3.4.5"}"#).is_err());
        assert!(parse_release("not json").is_err());
    }

    #[test]
    fn version_comparison_normalizes_prefix_and_width() {
        assert!(is_newer("v0.1.2", "0.1.1"));
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(is_newer("1.0", "0.9.9"));
        assert!(is_newer("0.1.1", "0.1"));
        assert!(is_newer("0.2.0-rc.1", "0.1.1"));
        assert!(!is_newer("0.1.1", "0.1.1"));
        assert!(!is_newer("v0.1.0", "0.1.1"));
        assert!(!is_newer("nightly", "0.1.1"));
        assert!(!is_newer("0.1.1", ""));
    }

    #[test]
    fn settings_label_reflects_state() {
        assert_eq!(
            UpdateStatus::Idle.settings_label("0.1.1", ""),
            "v0.1.1 (click to check)"
        );
        assert_eq!(
            UpdateStatus::Checking.settings_label("0.1.1", ""),
            "Checking..."
        );
        assert_eq!(
            UpdateStatus::UpToDate.settings_label("0.1.1", ""),
            "v0.1.1 is up to date"
        );
        let available = UpdateStatus::Available(release("0.2.0"));
        assert_eq!(available.settings_label("0.1.1", ""), "v0.2.0 available");
        assert_eq!(
            available.settings_label("0.1.1", "0.2.0"),
            "v0.2.0 available (skipped)"
        );
        assert_eq!(
            UpdateStatus::Failed("offline".to_string()).settings_label("0.1.1", ""),
            "check failed: offline"
        );
    }

    #[test]
    fn banner_hides_only_the_skipped_version() {
        let available = UpdateStatus::Available(release("0.2.0"));
        assert_eq!(
            available.banner_release("").map(|r| r.version.as_str()),
            Some("0.2.0")
        );
        assert!(available.banner_release("0.2.0").is_none());
        assert!(
            UpdateStatus::Available(release("0.3.0"))
                .banner_release("0.2.0")
                .is_some()
        );
        assert!(UpdateStatus::UpToDate.banner_release("").is_none());
        assert!(
            UpdateStatus::Failed("offline".to_string())
                .banner_release("")
                .is_none()
        );
    }

    #[test]
    fn open_url_rejects_non_http_schemes() {
        assert!(open_url("file:///etc/passwd").is_err());
        assert!(open_url("javascript:alert(1)").is_err());
        assert!(open_url("").is_err());
    }
}

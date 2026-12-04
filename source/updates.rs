//! Whether GitHub has a newer release: asked on Windows and Linux only when ⋯ ▸ Check for updates
//! is clicked, of this repository's latest published release, the one place releases come from. The
//! program downloads nothing itself; it links that release's page, where its files, SHA-256 and
//! attestation are. On Android, Google Play updates the app, and Check for updates opens its page
//! there ([`PLAY_PAGE`]) without asking GitHub (the owner, 2026-12-03: "the APK can be Google Play
//! update only").

use std::sync::{Arc, Mutex};
#[cfg(not(target_os = "android"))]
use std::time::Duration;

use serde_json::Value;

/// The app's page on Google Play, which Check for updates opens on Android.
pub const PLAY_PAGE: &str = "https://play.google.com/store/apps/details?id=levybytes.mp4snj";

/// What GitHub answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// This version is the latest release, or newer.
    Latest,
    /// A newer release, `version` (`0.2.0`), whose page is `page`.
    Newer { version: String, page: String },
    /// The repository has no published release.
    NoRelease,
    /// Why GitHub could not be asked, in English.
    Failed(String),
}

/// A check started by [`start`]: the answer once it comes.
#[derive(Clone, Default)]
pub struct Check {
    answer: Arc<Mutex<Option<Answer>>>,
}

impl Check {
    /// The answer, or `None` while GitHub is being asked.
    pub fn answer(&self) -> Option<Answer> {
        self.answer.lock().map_or(None, |a| a.clone())
    }

    /// A check already answered with `answer` (tests and screenshots).
    pub fn answered(answer: Answer) -> Check {
        Check { answer: Arc::new(Mutex::new(Some(answer))) }
    }
}

/// Ask GitHub on a thread of its own; `ctx` repaints when the answer comes.
#[cfg(not(target_os = "android"))]
pub fn start(ctx: &egui::Context) -> Check {
    let check = Check::default();
    let (slot, ctx) = (check.answer.clone(), ctx.clone());
    let spawned = std::thread::Builder::new().name("update check".into()).spawn(move || {
        let answer = ask(crate::app::REPOSITORY, env!("CARGO_PKG_VERSION"));
        if let Ok(mut a) = slot.lock() {
            *a = Some(answer);
        }
        ctx.request_repaint();
    });
    if let Err(e) = spawned {
        return Check::answered(Answer::Failed(e.to_string()));
    }
    check
}

/// GitHub's latest release of `repository` (`https://github.com/<owner>/<name>`) against
/// `current`.
#[cfg(not(target_os = "android"))]
pub fn ask(repository: &str, current: &str) -> Answer {
    let Some(path) = repository.strip_prefix("https://github.com/") else {
        return Answer::Failed(format!("{repository} is not a GitHub repository"));
    };
    let url = format!("https://api.github.com/repos/{path}/releases/latest");
    let text = match get(&url) {
        Ok((200, text)) => text,
        Ok((404, _)) => return Answer::NoRelease,
        Ok((403 | 429, _)) => return Answer::Failed("GitHub asks to wait before asking again".into()),
        Ok((code, _)) => return Answer::Failed(format!("GitHub answered {code}")),
        Err(e) => return Answer::Failed(e),
    };
    match serde_json::from_str::<Value>(&text) {
        Ok(json) => answer_for(&json, repository, current),
        Err(e) => Answer::Failed(format!("GitHub's answer can't be read: {e}")),
    }
}

#[cfg(not(target_os = "android"))]
const AGENT: &str = concat!("MP4-Split-N-Join/", env!("CARGO_PKG_VERSION"));
/// A release's description is short; a megabyte is far more than one needs.
#[cfg(not(target_os = "android"))]
const MOST: usize = 1 << 20;
#[cfg(not(target_os = "android"))]
const WAIT: Duration = Duration::from_secs(20);

/// GitHub's status for a GET of `url`, and its answer when the status is 200; over HTTPS with
/// GitHub's certificate checked by the system's own certificate store and rules.
#[cfg(not(target_os = "android"))]
fn get(url: &str) -> Result<(u16, String), String> {
    let tls = ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier).build();
    let config = ureq::Agent::config_builder().tls_config(tls).timeout_global(Some(WAIT)).http_status_as_error(false).user_agent(AGENT).build();
    let agent = ureq::Agent::new_with_config(config);
    let mut response = agent.get(url).header("Accept", "application/vnd.github+json").header("X-GitHub-Api-Version", "2022-11-28").call().map_err(|e| e.to_string())?;
    let status = response.status().as_u16();
    if status != 200 {
        return Ok((status, String::new()));
    }
    let text = response.body_mut().with_config().limit(MOST as u64).read_to_string().map_err(|e| e.to_string())?;
    Ok((status, text))
}

/// What GitHub's answer `json` for the latest release of `repository` means for `current`.
pub fn answer_for(json: &Value, repository: &str, current: &str) -> Answer {
    let Some(tag) = json.get("tag_name").and_then(Value::as_str) else {
        return Answer::Failed("GitHub's answer has no release tag".into());
    };
    let (Some(latest), Some(running)) = (version(tag), version(current)) else {
        return Answer::Failed(format!("the latest release's tag `{}` is not a version", tag.chars().take(40).collect::<String>()));
    };
    if latest <= running {
        return Answer::Latest;
    }
    // the page is made from the repository and a tag that is only a version, never taken from
    // the answer, so the link goes nowhere but this repository's releases
    Answer::Newer { version: format!("{}.{}.{}", latest.0, latest.1, latest.2), page: format!("{repository}/releases/tag/{tag}") }
}

/// `v0.2.0` or `0.2.0` as its three numbers.
fn version(text: &str) -> Option<(u64, u64, u64)> {
    let mut parts = text.strip_prefix('v').unwrap_or(text).split('.');
    let mut number = || parts.next().filter(|p| !p.is_empty() && p.len() <= 9 && p.bytes().all(|b| b.is_ascii_digit()))?.parse().ok();
    let v = (number()?, number()?, number()?);
    parts.next().is_none().then_some(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const REPO: &str = "https://github.com/LevyBytes/MP4-Split-N-Join";

    #[test]
    fn a_newer_release_links_its_page_in_this_repository() {
        let newer = answer_for(&json!({"tag_name": "v0.2.0", "html_url": "https://example.com/elsewhere"}), REPO, "0.1.0");
        assert_eq!(newer, Answer::Newer { version: "0.2.0".into(), page: format!("{REPO}/releases/tag/v0.2.0") });
        assert_eq!(answer_for(&json!({"tag_name": "v0.1.10"}), REPO, "0.1.9"), Answer::Newer { version: "0.1.10".into(), page: format!("{REPO}/releases/tag/v0.1.10") }, "compared as numbers");
    }

    #[test]
    fn the_same_or_an_older_release_is_the_latest() {
        assert_eq!(answer_for(&json!({"tag_name": "v0.1.0"}), REPO, "0.1.0"), Answer::Latest);
        assert_eq!(answer_for(&json!({"tag_name": "0.0.9"}), REPO, "0.1.0"), Answer::Latest);
    }

    #[test]
    fn a_tag_that_is_not_a_version_is_not_followed() {
        for tag in ["v0.2.0/../../x", "v1.2", "v1.2.3.4", "latest", "v1.2.3-beta", ""] {
            assert!(matches!(answer_for(&json!({"tag_name": tag}), REPO, "0.1.0"), Answer::Failed(_)), "{tag}");
        }
        assert!(matches!(answer_for(&json!({}), REPO, "0.1.0"), Answer::Failed(_)));
    }
}

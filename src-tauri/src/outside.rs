// Links that leave oriole from its own interface: the release page, a bug
// report and the support page. The shell asks for one of these by name and
// never sends a URL, so nothing in the interface can open anything else.
// Links inside service pages are links.rs's business.

use serde::Deserialize;
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

use crate::trace::link_trace;

const REPOSITORY: &str = "https://github.com/rifatpriyo/oriole";
const EMAIL: &str = "rspriyo9s3@gmail.com";
const SUPPORT: &str = "https://www.supportkori.com/rifatpriyo";

/// What a person can type about a problem, in characters.
const LONGEST_SUMMARY: usize = 200;
const LONGEST_TITLE: usize = 60;
/// Windows passes the address to the browser, and very long ones can get lost
/// on the way. GitHub itself would take several times as much.
const LONGEST_ISSUE_URL: usize = 2_000;
/// Some mail apps cut longer ones.
const LONGEST_MAILTO: usize = 1_800;

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Target {
    Release { version: String },
    Issue { summary: String },
    Email { summary: String },
    Support,
}

/// The versions and the two looks settings that help to find a bug, and
/// nothing else. Never add which services someone uses, accounts, unread
/// counts, notifications, file names or paths, the PIN, or the trace log.
struct Facts {
    oriole: String,
    windows: Option<String>,
    webview: Option<String>,
    rail: String,
    theme: String,
}

impl Facts {
    fn read(app: &AppHandle) -> Self {
        let (rail, theme) = crate::appearance::names(app);
        Self {
            oriole: app.package_info().version.to_string(),
            windows: windows_version(),
            webview: tauri::webview_version().ok(),
            rail,
            theme,
        }
    }

    /// "oriole 0.6.0 · Windows 11 24H2 (build 26100) · WebView2 131.0 · rail left · theme oriole"
    fn line(&self) -> String {
        let mut parts = vec![format!("oriole {}", self.oriole)];
        parts.extend(self.windows.clone());
        let engine = if cfg!(target_os = "macos") {
            "WebKit"
        } else {
            "WebView2"
        };
        parts.extend(self.webview.as_ref().map(|it| format!("{engine} {it}")));
        parts.push(format!("rail {}", self.rail));
        parts.push(format!("theme {}", self.theme));
        parts.join(" · ")
    }
}

/// "Windows 11 24H2 (build 26100)". The name comes from the build number,
/// because the registry still calls Windows 11 "Windows 10".
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn windows_label(build: &str, release: Option<&str>) -> Option<String> {
    let number: u32 = build.trim().parse().ok()?;
    let name = if number >= 22_000 { "11" } else { "10" };
    let release = release
        .map(str::trim)
        .filter(|release| !release.is_empty())
        .map(|release| format!(" {release}"))
        .unwrap_or_default();
    Some(format!("Windows {name}{release} (build {number})"))
}

fn windows_version() -> Option<String> {
    #[cfg(windows)]
    {
        use winreg::{enums::HKEY_LOCAL_MACHINE, RegKey};
        let key = RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
            .ok()?;
        let build: String = key.get_value("CurrentBuild").ok()?;
        let release: Option<String> = key.get_value("DisplayVersion").ok();
        windows_label(&build, release.as_deref())
    }
    #[cfg(target_os = "macos")]
    {
        mac_version()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    None
}

/// "macOS 15.6 (24G84)"
#[cfg(target_os = "macos")]
fn mac_version() -> Option<String> {
    use objc2::runtime::AnyObject;
    use objc2_foundation::{ns_string, NSDictionary, NSString, NSURL};

    let file = NSURL::fileURLWithPath(ns_string!(
        "/System/Library/CoreServices/SystemVersion.plist"
    ));
    let facts = unsafe { NSDictionary::<NSString, AnyObject>::dictionaryWithContentsOfURL_error(&file) }.ok()?;
    let read = |key: &NSString| {
        let value = facts.objectForKey(key)?.downcast::<NSString>().ok()?;
        Some(value.to_string())
    };
    Some(format!(
        "macOS {} ({})",
        read(ns_string!("ProductVersion"))?,
        read(ns_string!("ProductBuildVersion"))?
    ))
}

/// One line, without control characters, no longer than the field allows.
fn tidy(summary: &str) -> String {
    let line: String = summary
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect();
    line.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(LONGEST_SUMMARY)
        .collect()
}

fn report(summary: &str, facts: &str) -> String {
    let happened = if summary.is_empty() {
        "Describe what went wrong."
    } else {
        summary
    };
    format!(
        "**What happened**\n{happened}\n\n**Steps to reproduce**\n1.\n2.\n\n**What you expected**\n\n\n---\n{facts}\n"
    )
}

/// Percent-encodes everything but letters, digits and `-._~`.
fn encoded(text: &str) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// Builds an address, and shortens the summary until it is short enough.
fn fitted(summary: &str, longest: usize, build: impl Fn(&str) -> String) -> String {
    let full = build(summary);
    if full.len() <= longest {
        return full;
    }
    let mut kept: Vec<char> = summary.chars().collect();
    while kept.pop().is_some() {
        let text: String = kept.iter().collect();
        let shorter = build(&format!("{}…", text.trim_end()));
        if shorter.len() <= longest {
            return shorter;
        }
    }
    build("")
}

fn issue_url(summary: &str, facts: &str) -> String {
    fitted(&tidy(summary), LONGEST_ISSUE_URL, |summary| {
        let title: String = summary.chars().take(LONGEST_TITLE).collect();
        format!(
            "{REPOSITORY}/issues/new?title={}&body={}&labels=bug",
            encoded(&format!("Bug: {title}")),
            encoded(&report(summary, facts)),
        )
    })
}

fn mailto(summary: &str, facts: &str, version: &str) -> String {
    fitted(&tidy(summary), LONGEST_MAILTO, |summary| {
        // Mail wants CRLF at the end of a line (RFC 6068).
        let body = report(summary, facts).replace('\n', "\r\n");
        format!(
            "mailto:{EMAIL}?subject={}&body={}",
            encoded(&format!("oriole bug report ({version})")),
            encoded(&body),
        )
    })
}

/// `1.2.3`, or `1.2.3-beta.1`.
fn plain_version(version: &str) -> bool {
    let (core, pre) = match version.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (version, None),
    };
    let numbers: Vec<_> = core.split('.').collect();
    numbers.len() == 3
        && numbers
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
        && pre.is_none_or(|pre| {
            !pre.is_empty()
                && pre
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b".-".contains(&byte))
        })
}

fn address(target: &Target, facts: &Facts) -> Result<String, String> {
    Ok(match target {
        Target::Release { version } if plain_version(version) => {
            format!("{REPOSITORY}/releases/tag/v{version}")
        }
        Target::Release { .. } => return Err("That release could not be found.".into()),
        Target::Issue { summary } => issue_url(summary, &facts.line()),
        Target::Email { summary } => mailto(summary, &facts.line(), &facts.oriole),
        Target::Support => SUPPORT.into(),
    })
}

/// Opens one of the known pages in the default browser or mail app.
#[tauri::command]
pub async fn open_link(app: AppHandle, target: Target) -> Result<(), String> {
    crate::lock::require_unlocked(&app)?;
    let url = address(&target, &Facts::read(&app))?;
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|error| {
            // The address itself holds what the person typed, so it stays out.
            link_trace!("open_link failed: {error}");
            match target {
                Target::Email { .. } => {
                    format!("Couldn't open your email app. You can write to {EMAIL}.")
                }
                _ => "Couldn't open your browser.".into(),
            }
        })
}

/// The last line of a report, for the clipboard.
#[tauri::command]
pub async fn report_details(app: AppHandle) -> Result<String, String> {
    crate::lock::require_unlocked(&app)?;
    Ok(Facts::read(&app).line())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts() -> Facts {
        Facts {
            oriole: "0.6.0".into(),
            windows: windows_label("26100", Some("24H2")),
            webview: Some("131.0.2903.70".into()),
            rail: "left".into(),
            theme: "oriole".into(),
        }
    }

    #[cfg(not(target_os = "macos"))]
    const LINE: &str = "oriole 0.6.0 · Windows 11 24H2 (build 26100) · WebView2 131.0.2903.70 · rail left · theme oriole";
    #[cfg(target_os = "macos")]
    const LINE: &str = "oriole 0.6.0 · Windows 11 24H2 (build 26100) · WebKit 131.0.2903.70 · rail left · theme oriole";

    /// Undoes `encoded`, as a browser does.
    fn decoded(text: &str) -> String {
        let bytes = text.as_bytes();
        let mut out = Vec::new();
        let mut at = 0;
        while at < bytes.len() {
            if bytes[at] == b'%' {
                out.push(u8::from_str_radix(&text[at + 1..at + 3], 16).unwrap());
                at += 3;
            } else {
                out.push(bytes[at]);
                at += 1;
            }
        }
        String::from_utf8(out).unwrap()
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn this_mac_is_named_with_its_build() {
        let version = mac_version().unwrap();
        assert!(version.starts_with("macOS ") && version.ends_with(')'), "{version}");
    }

    #[test]
    fn windows_is_named_by_its_build() {
        let label = |build, release| windows_label(build, release).unwrap();
        assert_eq!(
            label("26100", Some("24H2")),
            "Windows 11 24H2 (build 26100)"
        );
        assert_eq!(label("22000", None), "Windows 11 (build 22000)");
        assert_eq!(
            label("19045", Some("22H2")),
            "Windows 10 22H2 (build 19045)"
        );
        assert_eq!(windows_label("unknown", None), None);
    }

    #[test]
    fn the_details_are_five_facts_and_nothing_about_the_person() {
        assert_eq!(facts().line(), LINE);
        let bare = Facts {
            windows: None,
            webview: None,
            ..facts()
        };
        assert_eq!(bare.line(), "oriole 0.6.0 · rail left · theme oriole");
        let text = report("", LINE).to_lowercase();
        for service in crate::services::Service::ALL {
            assert!(!text.contains(&service.spec().name.to_lowercase()));
        }
        for private in ["pin", "unread", "users", "appdata", "@", ":\\"] {
            assert!(!text.contains(private), "{private}");
        }
    }

    #[test]
    fn a_report_holds_the_summary_or_asks_for_one() {
        assert!(report("", LINE).starts_with("**What happened**\nDescribe what went wrong.\n"));
        let filled = report("Slack is blank", LINE);
        assert!(filled.starts_with("**What happened**\nSlack is blank\n\n**Steps to reproduce**"));
        assert!(filled.ends_with(&format!("---\n{LINE}\n")));
    }

    #[test]
    fn an_issue_keeps_special_characters_out_of_the_address() {
        let url = issue_url("Discord & Slack #2 won't load?\nবাংলা", LINE);
        let (page, query) = url.split_once('?').unwrap();
        assert_eq!(page, "https://github.com/rifatpriyo/oriole/issues/new");
        assert!(query.is_ascii() && !query.contains(' ') && !query.contains('#'));
        let parts: Vec<_> = query.split('&').collect();
        assert_eq!(parts.len(), 3);
        assert_eq!(
            decoded(parts[0]),
            "title=Bug: Discord & Slack #2 won't load? বাংলা"
        );
        assert_eq!(
            decoded(parts[1]),
            format!(
                "body={}",
                report("Discord & Slack #2 won't load? বাংলা", LINE)
            )
        );
        assert_eq!(parts[2], "labels=bug");
        assert!(issue_url("", LINE).contains("title=Bug%3A%20&"));
    }

    #[test]
    fn a_mail_uses_crlf_and_percent_encoded_spaces() {
        let url = mailto("It broke", LINE, "0.6.0");
        assert!(url.starts_with(
            "mailto:rspriyo9s3@gmail.com?subject=oriole%20bug%20report%20%280.6.0%29&body="
        ));
        assert!(url.contains("%0D%0AIt%20broke%0D%0A") && !url.contains('+'));
    }

    #[test]
    fn long_text_is_shortened_until_the_address_fits() {
        let long = "ক".repeat(500);
        for (url, longest) in [
            (issue_url(&long, LINE), LONGEST_ISSUE_URL),
            (mailto(&long, LINE, "0.6.0"), LONGEST_MAILTO),
        ] {
            assert!(url.len() <= longest);
            assert!(decoded(&url).contains('…') && decoded(&url).contains(LINE));
        }
        assert_eq!(tidy(&"a".repeat(500)).len(), LONGEST_SUMMARY);
    }

    #[test]
    fn only_a_plain_version_opens_a_release() {
        for good in ["0.6.0", "10.20.30", "1.0.0-beta.1"] {
            assert!(plain_version(good), "{good}");
        }
        for bad in [
            "",
            "0.6",
            "v0.6.0",
            "0.6.0/../..",
            "0.6.0?x=1",
            "0.6.0-",
            "0..6",
            "0.6.0-a b",
        ] {
            assert!(!plain_version(bad), "{bad}");
        }
        let page = address(
            &Target::Release {
                version: "0.6.0".into(),
            },
            &facts(),
        );
        assert_eq!(page.unwrap(), format!("{REPOSITORY}/releases/tag/v0.6.0"));
    }

    #[test]
    fn the_shell_asks_by_name() {
        for json in [
            r#"{"kind":"release","version":"0.6.0"}"#,
            r#"{"kind":"issue","summary":""}"#,
            r#"{"kind":"email","summary":""}"#,
            r#"{"kind":"support"}"#,
        ] {
            assert!(serde_json::from_str::<Target>(json).is_ok(), "{json}");
        }
        assert!(serde_json::from_str::<Target>(r#"{"kind":"url","url":"https://x"}"#).is_err());
    }
}

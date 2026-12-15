// What differs on a Mac. The updater puts the new app in the old one's place
// and returns, where on Windows an installer takes over and starts it.

use std::{path::Path, process::Command};

use tauri::AppHandle;
use tauri_plugin_updater::{Error, Update};

use super::tidy_up;
use crate::trace::link_trace;

/// Waits for this copy to end, because two can't run side by side, then opens
/// the app as a double-click would. That leaves out the arguments this copy was
/// started with, so a quiet start at login doesn't hide the new version.
const REOPEN: &str =
    r#"while /bin/kill -0 "$1" 2>/dev/null; do /bin/sleep 0.2; done; exec /usr/bin/open "$2""#;

/// A newer release may have nothing for Macs. Then this Mac is up to date.
pub fn only_for_this_mac(
    found: Result<Option<Update>, Error>,
) -> Result<Option<Update>, Error> {
    match found {
        Err(Error::TargetNotFound(_) | Error::TargetsNotFound(_)) => {
            link_trace!("the latest release has no Mac version");
            Ok(None)
        }
        found => found,
    }
}

/// The download's size, where release-manifest.ps1 or a person put it beside
/// the Mac version's address.
pub fn size(update: &Update) -> Option<u64> {
    let platforms = update.raw_json.get("platforms")?.as_object()?;
    platforms
        .values()
        .find(|it| it.get("url").and_then(|url| url.as_str()) == Some(update.download_url.as_str()))?
        .get("size")?
        .as_u64()
}

/// An app on its disk image, or one that macOS runs from a hidden copy, can't
/// be replaced. Said before anything is downloaded.
pub fn can_replace() -> Result<(), &'static str> {
    if std::env::current_exe().is_ok_and(|path| crate::startup::macos::settled(&path)) {
        Ok(())
    } else {
        Err("Move oriole to your Applications folder, open it from there and try again.")
    }
}

fn bundle(executable: &Path) -> Option<&Path> {
    executable
        .ancestors()
        .find(|folder| folder.extension().is_some_and(|it| it == "app"))
}

pub fn reopen(app: &AppHandle) {
    tidy_up(app);
    let started = std::env::current_exe().ok().is_some_and(|executable| {
        bundle(&executable).is_some_and(|bundle| {
            Command::new("/bin/sh")
                .args(["-c", REOPEN, "oriole"])
                .arg(std::process::id().to_string())
                .arg(bundle)
                .spawn()
                .is_ok()
        })
    });
    if !started {
        eprintln!("Could not reopen oriole after the update.");
    }
    app.exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_without_a_mac_version_is_not_an_update() {
        for error in [
            Error::TargetNotFound("darwin-aarch64".into()),
            Error::TargetsNotFound(vec!["darwin-aarch64-app".into()]),
        ] {
            assert!(matches!(only_for_this_mac(Err(error)), Ok(None)));
        }
        // Anything else is still a failed check.
        assert!(only_for_this_mac(Err(Error::ReleaseNotFound)).is_err());
    }

    #[test]
    fn the_app_is_found_from_its_program() {
        assert_eq!(
            bundle(Path::new("/Applications/oriole.app/Contents/MacOS/oriole")),
            Some(Path::new("/Applications/oriole.app"))
        );
        assert_eq!(bundle(Path::new("/usr/local/bin/oriole")), None);
    }
}

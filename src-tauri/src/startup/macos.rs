// Opening at login on macOS: a launch agent in ~/Library/LaunchAgents, which
// System Settings lists under General, Login Items.

use std::path::Path;

use objc2_foundation::{NSString, NSURL};
use objc2_service_management::{SMAppService, SMAppServiceStatus};
use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::{AutoLaunchManager, ManagerExt};

use super::{read_or_change, Registration, RegistrationState};

struct LaunchAgent<'a> {
    manager: &'a AutoLaunchManager,
    file: Option<std::path::PathBuf>,
}

impl LaunchAgent<'_> {
    /// Switched off in System Settings. Writing the file again doesn't undo
    /// that, so only the person can.
    fn refused(&self) -> bool {
        let Some(file) = self.file.as_deref().and_then(Path::to_str) else {
            return false;
        };
        let url = NSURL::fileURLWithPath(&NSString::from_str(file));
        let status = unsafe { SMAppService::statusForLegacyURL(&url) };
        status == SMAppServiceStatus::RequiresApproval
    }
}

impl Registration for LaunchAgent<'_> {
    fn registered(&self) -> Option<bool> {
        let registered = self.manager.is_enabled().ok()?;
        Some(registered && !self.refused())
    }

    fn set_registered(&self, enabled: bool) -> bool {
        if enabled {
            self.manager.enable().is_ok()
        } else {
            self.manager.disable().is_ok()
        }
    }
}

/// Whether the app is where it will still be at the next login. An app opened
/// from its disk image isn't, nor is one that macOS runs from a hidden copy
/// because it was never moved out of Downloads.
pub(crate) fn settled(executable: &Path) -> bool {
    let bundled = executable
        .ancestors()
        .any(|folder| folder.extension().is_some_and(|it| it == "app"));
    bundled
        && !executable.starts_with("/Volumes")
        && !executable
            .components()
            .any(|part| part.as_os_str() == "AppTranslocation")
}

pub(super) fn registration_state(app: &AppHandle, requested: Option<bool>) -> RegistrationState {
    if !std::env::current_exe().is_ok_and(|path| settled(&path)) {
        return RegistrationState {
            enabled: None,
            error: Some("Move oriole to your Applications folder and open it from there to start it when you log in."),
        };
    }
    let manager = app.autolaunch();
    let name = &app.package_info().name;
    let agent = LaunchAgent {
        manager: &manager,
        file: app
            .path()
            .home_dir()
            .ok()
            .map(|home| home.join(format!("Library/LaunchAgents/{name}.plist"))),
    };
    read_or_change(&agent, requested)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_app_that_stays_where_it_is_can_open_at_login() {
        for path in [
            "/Applications/oriole.app/Contents/MacOS/oriole",
            "/Users/someone/Applications/oriole.app/Contents/MacOS/oriole",
        ] {
            assert!(settled(Path::new(path)), "{path}");
        }
        for path in [
            "/Volumes/oriole/oriole.app/Contents/MacOS/oriole",
            "/private/var/folders/ab/T/AppTranslocation/1/d/oriole.app/Contents/MacOS/oriole",
            "/Users/someone/oriole/src-tauri/target/debug/oriole",
        ] {
            assert!(!settled(Path::new(path)), "{path}");
        }
    }
}

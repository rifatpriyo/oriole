// Signing out of services by deleting their profile folders.
//
// WebView2 keeps a profile's files locked while its browser processes run, and
// they outlive the view for a moment. So the work is written to a marker file
// first. Removing one service deletes its folder in the background. Resetting
// the PIN restarts oriole and deletes every folder before any service opens.
// Whatever is still locked stays in the marker for the next launch, and that
// service won't open until its old sign-in is gone.
//
// Every deletion goes through `delete_profile`, which refuses any path that is
// not a folder directly inside `profiles`.

use std::{
    collections::BTreeSet,
    fs, io,
    path::{Component, Path, PathBuf},
    sync::{Mutex, MutexGuard},
    time::Duration,
};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::{services::ServiceAccount, settings};

const FILE: &str = "reset-pending.json";
const PROFILES: &str = "profiles";
const RETRY: Duration = Duration::from_millis(250);
/// After a restart the old WebView2 processes may need a few seconds to exit.
const ROUNDS: u32 = 24;
/// On an ordinary launch nothing else should be using the folder.
const LEFTOVER_ROUNDS: u32 = 4;

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
struct Pending {
    /// A PIN reset: every profile, the PIN and the download history.
    everything: bool,
    /// Profile folders still to delete.
    profiles: BTreeSet<String>,
}

#[derive(Default)]
pub struct Reset(Mutex<Pending>);

impl Reset {
    fn lock(&self) -> MutexGuard<'_, Pending> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// The path of a profile folder, if `name` is one plain folder name.
fn profile_path(local_data: &Path, name: &str) -> Option<PathBuf> {
    let mut parts = Path::new(name).components();
    match (parts.next(), parts.next()) {
        (Some(Component::Normal(only)), None) if only == name => {
            Some(local_data.join(PROFILES).join(only))
        }
        _ => None,
    }
}

/// Deletes one profile folder. A folder that is already gone is a success.
fn delete_profile(local_data: &Path, name: &str) -> io::Result<()> {
    let path = profile_path(local_data, name).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "Only a profile folder can be deleted.",
        )
    })?;
    match fs::remove_dir_all(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// The names of every folder in `profiles`.
fn profile_names(local_data: &Path) -> BTreeSet<String> {
    let Ok(entries) = fs::read_dir(local_data.join(PROFILES)) else {
        return BTreeSet::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| profile_path(local_data, name).is_some())
        .collect()
}

fn remove_file(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Writes the marker, or removes it once there is nothing left to do.
fn store(app: &AppHandle, pending: &Pending) -> Result<(), String> {
    let path = settings::path(app, FILE)?;
    if *pending == Pending::default() {
        remove_file(&path)
    } else {
        settings::write(&path, pending)
    }
    .map_err(|error| format!("Could not save the sign-out. {error}"))
}

fn store_or_report(app: &AppHandle, pending: &Pending) {
    if let Err(error) = store(app, pending) {
        eprintln!("{error}");
    }
}

/// Records a full reset. The next launch carries it out.
pub fn schedule_everything(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<Reset>();
    let mut pending = state.lock();
    let mut updated = pending.clone();
    updated.everything = true;
    store(app, &updated).map_err(|_| "Could not reset your PIN. Try again.")?;
    *pending = updated;
    Ok(())
}

/// Carries out whatever the last session left to do. Runs before any webview
/// exists. Returns true after a full reset.
pub fn run(app: &AppHandle) -> bool {
    let (Ok(marker), Ok(local_data)) = (settings::path(app, FILE), app.path().app_local_data_dir())
    else {
        return false;
    };
    #[cfg(target_os = "macos")]
    crate::profile::macos::tidy_stores(app, &local_data);
    let mut pending: Pending = settings::read(&marker);
    if pending == Pending::default() {
        return false;
    }

    let everything = pending.everything;
    if everything {
        pending.profiles.append(&mut profile_names(&local_data));
    }
    let rounds = if everything { ROUNDS } else { LEFTOVER_ROUNDS };
    for round in 0..rounds {
        pending
            .profiles
            .retain(|name| delete_profile(&local_data, name).is_err());
        if pending.profiles.is_empty() {
            break;
        }
        if round + 1 < rounds {
            std::thread::sleep(RETRY);
        }
    }
    for name in &pending.profiles {
        crate::trace::link_trace!("reset could not delete {name} yet");
    }

    if everything {
        if let Ok(data) = app.path().app_data_dir() {
            if let Err(error) = remove_file(&data.join(crate::downloads::HISTORY_FILE)) {
                eprintln!("Could not clear the download history. {error}");
            }
        }
        // Without this the next launch would reset a PIN that was just made. If
        // the old PIN can't be deleted, the whole reset has to run again.
        pending.everything = settings::path(app, crate::lock::FILE)
            .and_then(|path| remove_file(&path).map_err(|error| error.to_string()))
            .is_err();
    }
    store_or_report(app, &pending);
    *app.state::<Reset>().lock() = pending;
    everything
}

/// Whether some sign-ins are still waiting to be removed.
pub fn incomplete(app: &AppHandle) -> bool {
    *app.state::<Reset>().lock() != Pending::default()
}

/// Deletes one removed account's profile, in the background. Its views must
/// already be closed.
pub fn sign_out(app: &AppHandle, account: ServiceAccount) {
    let Ok(local_data) = app.path().app_local_data_dir() else {
        return;
    };
    let name = account.profile_folder();
    {
        let state = app.state::<Reset>();
        let mut pending = state.lock();
        pending.profiles.insert(name.clone());
        // On disk before the work starts, so quitting now still finishes it.
        store_or_report(app, &pending);
    }
    let app = app.clone();
    std::thread::spawn(move || {
        for _ in 0..ROUNDS {
            if try_finish(&app, &local_data, &name) {
                #[cfg(target_os = "macos")]
                crate::profile::macos::tidy_stores(&app, &local_data);
                return;
            }
            std::thread::sleep(RETRY);
        }
        eprintln!("Could not delete {name} yet. oriole will try again next time it starts.");
    });
}

/// Tries one waiting deletion. Returns true when the folder is not, or no
/// longer, waiting. The lock is held throughout, so a profile made afterwards
/// is never the one that gets deleted.
fn try_finish(app: &AppHandle, local_data: &Path, name: &str) -> bool {
    let state = app.state::<Reset>();
    let mut pending = state.lock();
    if !pending.profiles.contains(name) {
        return true;
    }
    if delete_profile(local_data, name).is_err() {
        return false;
    }
    pending.profiles.remove(name);
    store_or_report(app, &pending);
    true
}

/// Call before opening a service. Its old sign-in must be gone first.
pub fn ready_to_open(
    app: &AppHandle,
    local_data: &Path,
    account: ServiceAccount,
) -> Result<(), String> {
    if try_finish(app, local_data, &account.profile_folder()) {
        Ok(())
    } else {
        Err(format!(
            "Still signing out of {}. Try again in a moment, or restart oriole.",
            crate::addons::name(app, account)
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_folder_names_inside_profiles_are_accepted() {
        let root = Path::new("local-data");
        assert_eq!(
            profile_path(root, "svc-discord"),
            Some(root.join("profiles").join("svc-discord"))
        );
        for name in [
            "",
            ".",
            "..",
            "../app.oriole",
            "svc-discord/..",
            "svc-discord/../..",
            "svc-discord/",
            "svc-discord/Cookies",
            "/",
            "/Downloads",
        ] {
            assert_eq!(profile_path(root, name), None, "{name:?}");
        }
        #[cfg(windows)]
        for name in [r"C:\Users", "C:", r"..\..", r"svc-discord\Cookies", r"\\server\share"] {
            assert_eq!(profile_path(root, name), None, "{name:?}");
        }
    }

    #[test]
    fn deleting_every_profile_leaves_everything_else_alone() {
        let root = tempfile::tempdir().unwrap();
        let local = root.path().join("local");
        let downloads = root.path().join("Downloads");
        for folder in [
            "profiles/svc-discord/EBWebView",
            "profiles/svc-outlook",
            // Extra accounts, and one that was removed but is still on disk.
            "profiles/svc-gmail-2/EBWebView",
            "profiles/svc-gmail-4",
            "toast-icons",
        ] {
            fs::create_dir_all(local.join(folder)).unwrap();
        }
        fs::create_dir_all(&downloads).unwrap();
        fs::write(local.join("profiles/svc-discord/Cookies"), "signed in").unwrap();
        fs::write(local.join("profiles/note.txt"), "a file, not a folder").unwrap();
        fs::write(downloads.join("report.pdf"), "kept").unwrap();

        let names = profile_names(&local);
        assert_eq!(
            names,
            BTreeSet::from(
                ["svc-discord", "svc-gmail-2", "svc-gmail-4", "svc-outlook"].map(str::to_owned)
            )
        );
        for name in &names {
            delete_profile(&local, name).unwrap();
            // A second try finds nothing left and is still fine.
            delete_profile(&local, name).unwrap();
        }
        assert!(profile_names(&local).is_empty());
        assert!(local.join("toast-icons").is_dir());
        assert!(local.join("profiles/note.txt").is_file());
        assert!(downloads.join("report.pdf").is_file());

        assert!(delete_profile(&local, "../toast-icons").is_err());
        assert!(delete_profile(&local, "../../Downloads").is_err());
        assert!(local.join("toast-icons").is_dir() && downloads.is_dir());
    }

    #[test]
    fn a_missing_or_broken_marker_means_nothing_to_do() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join(FILE);
        assert_eq!(settings::read::<Pending>(&file), Pending::default());
        fs::write(&file, "nonsense").unwrap();
        assert_eq!(settings::read::<Pending>(&file), Pending::default());
        let pending = Pending {
            everything: true,
            profiles: BTreeSet::from(["svc-slack".to_owned()]),
        };
        settings::write(&file, &pending).unwrap();
        assert_eq!(settings::read::<Pending>(&file), pending);
    }
}

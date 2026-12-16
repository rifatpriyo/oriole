// Sign-ins on macOS.
//
// WebKit doesn't keep a page's cookies and storage in a folder that oriole
// chooses, but in a store known by a UUID. Each account's profile folder holds
// the UUID of its store. Deleting the folder, as signing out does, therefore
// makes the store unreachable at once, and a later account starts with a new
// one. The stores that no folder names any more are deleted afterwards.

use std::{
    collections::HashSet,
    fs, io,
    path::Path,
    sync::OnceLock,
    time::Duration,
};

use objc2_foundation::{ns_string, NSBundle, NSProcessInfo, NSString};
use tauri::AppHandle;
use uuid::Uuid;

const FILE: &str = "data-store";
const KEY_FILE: &str = "crypto-key";
const KEY_LENGTH: usize = 16;
/// WebKit holds a store for some time after its last page has closed.
const RETRIES: [u64; 5] = [1, 2, 5, 15, 60];

fn read_store(profile: &Path) -> Option<Uuid> {
    let text = fs::read_to_string(profile.join(FILE)).ok()?;
    Uuid::try_parse(text.trim()).ok()
}

/// The store of the account whose profile folder this is, made on first use.
pub fn data_store(profile: &Path) -> io::Result<[u8; 16]> {
    if let Some(store) = read_store(profile) {
        return Ok(store.into_bytes());
    }
    let store = Uuid::new_v4();
    fs::write(profile.join(FILE), store.to_string())?;
    Ok(store.into_bytes())
}

/// The key WebKit protects an account's stored encryption keys with. WhatsApp
/// keeps its messages under such keys.
///
/// Left to itself WebKit puts one for the whole app in the keychain. But the
/// keychain knows an app that isn't signed by an Apple developer only by its
/// exact build: after every update macOS would ask for the login password, and
/// the page would stand still until someone answered. So the key is kept with
/// the rest of the account's data, as WebView2 does on Windows.
pub fn crypto_key(profile: &Path) -> io::Result<Vec<u8>> {
    use std::{io::Write, os::unix::fs::OpenOptionsExt};

    let file = profile.join(KEY_FILE);
    match fs::read(&file) {
        Ok(key) if key.len() == KEY_LENGTH => return Ok(key),
        Ok(_) => fs::remove_file(&file)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    // Random all through but for six bits that name the kind of UUID, so two
    // make a key with more than enough of it.
    let (first, second) = (Uuid::new_v4().into_bytes(), Uuid::new_v4().into_bytes());
    let key: Vec<u8> = first.iter().zip(second).map(|(a, b)| a ^ b.rotate_left(3)).collect();
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&file)?
        .write_all(&key)?;
    Ok(key)
}

/// The stores that still belong to an account. `None` if that can't be told,
/// and then nothing may be deleted.
fn stores_in_use(local_data: &Path) -> Option<HashSet<[u8; 16]>> {
    let entries = match fs::read_dir(local_data.join("profiles")) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Some(HashSet::new()),
        Err(_) => return None,
    };
    let mut stores = HashSet::new();
    for entry in entries {
        let profile = entry.ok()?.path();
        match fs::read_to_string(profile.join(FILE)) {
            Ok(text) => {
                stores.insert(Uuid::try_parse(text.trim()).ok()?.into_bytes());
            }
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                ) => {}
            Err(_) => return None,
        }
    }
    Some(stores)
}

/// Deletes the stores of accounts that are gone, in the background.
pub fn tidy_stores(app: &AppHandle, local_data: &Path) {
    let (app, local_data) = (app.clone(), local_data.to_path_buf());
    tauri::async_runtime::spawn(async move {
        for seconds in RETRIES {
            // Asked for first: a store listed here got its folder before it was
            // made, so an account added meanwhile is never mistaken for a lost one.
            let Ok(stores) = app.fetch_profile_identifiers().await else {
                return;
            };
            let Some(used) = stores_in_use(&local_data) else {
                return;
            };
            let mut left = false;
            for store in stores.into_iter().filter(|store| !used.contains(store)) {
                left |= app.remove_profile(store).await.is_err();
            }
            if !left {
                return;
            }
            let _ = tauri::async_runtime::spawn_blocking(move || {
                std::thread::sleep(Duration::from_secs(seconds));
            })
            .await;
        }
        crate::trace::link_trace!("some old sign-ins are still in use; the next start removes them");
    });
}

/// What Safari on this Mac calls itself. The pages run in the same engine, but
/// without the last part, WebKit's own name looks to many services like a
/// browser they don't know.
pub fn user_agent() -> &'static str {
    static AGENT: OnceLock<String> = OnceLock::new();
    AGENT.get_or_init(|| {
        let version = NSBundle::bundleWithPath(ns_string!("/Applications/Safari.app"))
            .and_then(|safari| {
                safari.objectForInfoDictionaryKey(ns_string!("CFBundleShortVersionString"))
            })
            .and_then(|version| version.downcast::<NSString>().ok())
            .map(|version| version.to_string())
            .filter(|version| plain_version(version))
            .unwrap_or_else(|| {
                // Safari has shared the number of its macOS since macOS 26. It
                // was three ahead before.
                let system = NSProcessInfo::processInfo().operatingSystemVersion().majorVersion;
                format!("{}.0", if system < 26 { system + 3 } else { system })
            });
        format!(
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 \
             (KHTML, like Gecko) Version/{version} Safari/605.1.15"
        )
    })
}

fn plain_version(version: &str) -> bool {
    !version.is_empty()
        && version
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_profile_keeps_its_own_store() {
        let root = tempfile::tempdir().unwrap();
        let profile = |name: &str| {
            let path = root.path().join("profiles").join(name);
            fs::create_dir_all(&path).unwrap();
            path
        };
        let (first, second) = (profile("gmail"), profile("gmail-2"));
        let store = data_store(&first).unwrap();
        assert_eq!(data_store(&first).unwrap(), store);
        assert_ne!(data_store(&second).unwrap(), store);

        // Signed out and added again: nothing of the old account comes back.
        fs::remove_dir_all(&first).unwrap();
        let first = profile("gmail");
        assert_ne!(data_store(&first).unwrap(), store);
    }

    #[test]
    fn a_crypto_key_stays_the_same_and_private() {
        use std::os::unix::fs::PermissionsExt;

        let profile = tempfile::tempdir().unwrap();
        let key = crypto_key(profile.path()).unwrap();
        assert_eq!(key.len(), KEY_LENGTH);
        assert_eq!(crypto_key(profile.path()).unwrap(), key);
        let file = fs::metadata(profile.path().join(KEY_FILE)).unwrap();
        assert_eq!(file.permissions().mode() & 0o777, 0o600);
        let other = tempfile::tempdir().unwrap();
        assert_ne!(crypto_key(other.path()).unwrap(), key);
    }

    #[test]
    fn only_stores_without_a_profile_are_lost() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(stores_in_use(root.path()), Some(HashSet::new()));
        let profiles = root.path().join("profiles");
        fs::create_dir_all(profiles.join("gmail")).unwrap();
        fs::create_dir_all(profiles.join("slack")).unwrap();
        fs::write(profiles.join(".DS_Store"), "a file").unwrap();
        let store = data_store(&profiles.join("gmail")).unwrap();
        assert_eq!(stores_in_use(root.path()), Some(HashSet::from([store])));

        // With one that can't be read, nothing is known to be lost.
        fs::write(profiles.join("slack").join(FILE), "nonsense").unwrap();
        assert_eq!(stores_in_use(root.path()), None);
    }

    #[test]
    fn the_user_agent_is_safaris() {
        let agent = user_agent();
        assert!(agent.starts_with("Mozilla/5.0 (Macintosh; "), "{agent}");
        assert!(agent.ends_with(" Safari/605.1.15"), "{agent}");
        assert!(plain_version("26.1") && !plain_version("26.") && !plain_version("26 beta"));
    }
}

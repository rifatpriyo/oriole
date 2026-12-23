<div align="center">

<img src="docs/logo.png" width="64" height="64" alt="">

<h1>oriole</h1>

<p><strong>Your messaging, mail and classroom services in one calm Windows app.</strong></p>

<p>
  <a href="CHANGELOG.md#v062"><img alt="Version 0.6.2" src="https://img.shields.io/badge/version-0.6.2-e4dcd0?style=flat-square&labelColor=2b2622"></a>
  <img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0078d4?style=flat-square">
  <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24c8db?style=flat-square">
  <img alt="Svelte 5" src="https://img.shields.io/badge/Svelte-5-ff3e00?style=flat-square">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-b7410e?style=flat-square">
  <img alt="WebView2" src="https://img.shields.io/badge/WebView2-Edge-0f6cbd?style=flat-square">
</p>

<p>
  <img src="public/service-icons/discord.svg" width="28" alt="Discord" title="Discord">&nbsp;
  <img src="public/service-icons/whatsapp.svg" width="28" alt="WhatsApp" title="WhatsApp">&nbsp;
  <img src="public/service-icons/classroom.svg" width="28" alt="Google Classroom" title="Google Classroom">&nbsp;
  <img src="public/service-icons/slack.svg" width="28" alt="Slack" title="Slack">&nbsp;
  <img src="public/service-icons/teams.svg" width="28" alt="Microsoft Teams" title="Microsoft Teams">&nbsp;
  <img src="public/service-icons/gmail.svg" width="28" alt="Gmail" title="Gmail">&nbsp;
  <img src="public/service-icons/outlook.svg" width="28" alt="Outlook" title="Outlook">&nbsp;
  <img src="public/service-icons/messenger.svg" width="28" alt="Messenger" title="Messenger">&nbsp;
  <img src="public/service-icons/telegram.svg" width="28" alt="Telegram" title="Telegram">
</p>

<p>
  <a href="https://rifatpriyo.github.io/oriole/"><strong>Website</strong></a> ·
  <a href="#-install"><strong>Install</strong></a> ·
  <a href="#-whats-new-in-v062">What's new</a> ·
  <a href="#-themes">Themes</a> ·
  <a href="#-using-oriole">Using oriole</a> ·
  <a href="#-build-on-windows">Build</a> ·
  <a href="#-troubleshooting">Troubleshooting</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

<img src="docs/screenshots/theme-oriole.png" width="880" alt="oriole in its own theme, warm charcoal and soft ivory, showing the service rail on the left and the start screen with a grid of eight services: Discord, WhatsApp, Classroom, Slack, Microsoft Teams, Gmail, Outlook and Telegram">

</div>

<br>

> [!NOTE]
> **Messaging is now oriole.** Install oriole and it offers to remove Messaging. Your sign-ins, settings, theme and downloads come with you the first time oriole opens.

oriole puts the official web apps for Discord, WhatsApp, Google Classroom, Slack, Microsoft Teams, Gmail, Outlook, Messenger and Telegram side by side in one window. Each service keeps its own sign-in and stays loaded while you switch, so a draft or an open chat is still there when you come back. There are no API keys and no developer accounts. You sign in on each provider's own page, exactly as you would in a browser.

<table>
  <tr>
    <td width="33%" valign="top">
      <h3>🧭 One rail, every service</h3>
      Switch with a click. Pages stay loaded, with unread badges where the service reports a count. Put the sidebar on the left, top, right or bottom.
    </td>
    <td width="33%" valign="top">
      <h3>🔐 Separate sign-ins</h3>
      More than one account for Discord, WhatsApp, Classroom, Slack, Gmail and Outlook, each with its own sign-in. A school account and a personal one never mix.
    </td>
    <td width="33%" valign="top">
      <h3>📥 Downloads in place</h3>
      Attachments save to your Downloads folder and appear in a pane with Open and Show in folder.
    </td>
  </tr>
  <tr>
    <td width="33%" valign="top">
      <h3>🎨 Six theme choices</h3>
      oriole, Paper, Lamplight, Graphite and Midnight, or Match Windows. The title bar follows the theme too.
    </td>
    <td width="33%" valign="top">
      <h3>🔔 Quiet alerts</h3>
      Opt-in Windows notifications per service, with the service logo and sound. Clicking one opens the service it came from.
    </td>
    <td width="33%" valign="top">
      <h3>🪟 Tray and startup</h3>
      Close to the tray, start quietly when you sign in to Windows, and preload the chats you choose.
    </td>
  </tr>
  <tr>
    <td width="33%" valign="top">
      <h3>🔢 PIN lock</h3>
      A 4-digit PIN each time oriole opens, so people using your PC can't read your messages. Lock it by hand or after time away.
    </td>
    <td width="33%" valign="top">
      <h3>🌙 Do not disturb</h3>
      Do not disturb with a dial, and the time left in the title bar. One alert at the end says what you missed.
    </td>
    <td width="33%" valign="top">
      <h3>💤 Sleep to save memory</h3>
      Let services you choose sleep when you aren't using them. They keep your place and wake when you open them.
    </td>
  </tr>
  <tr>
    <td width="33%" valign="top">
      <h3>🔎 Find in page</h3>
      Press Ctrl+F in any chat or inbox. Every match on the page is highlighted, and Enter steps through them.
    </td>
    <td width="33%" valign="top">
      <h3>💬 Notification history</h3>
      The last 50 notifications, kept only while oriole is running. The button is at the top right.
    </td>
    <td width="33%" valign="top">
      <h3>⬆️ Weekly update check</h3>
      Checks for updates once a week and shows what's new. Nothing downloads until you choose Update now.
    </td>
  </tr>
  <tr>
    <td width="33%" valign="top">
      <h3>⌨️ Search from the title bar</h3>
      Jump to any service or account, or run any action, from one box.
    </td>
    <td width="33%" valign="top">
      <h3>🔒 Lock with a shortcut</h3>
      Lock oriole with Ctrl+Shift+L, also while you are in a chat.
    </td>
    <td width="33%" valign="top">
      <h3>🐞 Report a bug from the title bar</h3>
      Open a GitHub issue or an email that is already filled in. You see all of it before you send it.
    </td>
  </tr>
</table>

## 📦 Install

### Windows

1. Download **oriole_0.6.2_x64-setup.exe** from the [latest release](https://github.com/rifatpriyo/oriole/releases/latest). You don't need the `.sig` and `latest.json` files.
2. Run it. The installer has no code-signing certificate, so Windows may warn you. If it does, choose **More info**, then **Run anyway**. Each release lists the installer's SHA-256 if you want to compare it first.
3. Open oriole and create a 4-digit PIN.

### Mac (preview)

For macOS 14 or later, on Apple silicon and Intel. Real sign-ins and alerts haven't been fully tested on a Mac yet.

1. Download [**oriole_0.6.1_universal.dmg**](https://github.com/rifatpriyo/oriole/releases/download/v0.6.1/oriole_0.6.1_universal.dmg), open it and drag **oriole** to **Applications**.
2. Open oriole from Applications. It has no Apple certificate yet, so macOS says it can't check the app. Close that message, and don't move the app to the Trash.
3. Open **System Settings → Privacy & Security**, scroll down to the message about oriole and click **Open Anyway**. Confirm with your password or Touch ID.
4. Open oriole again if it doesn't open by itself, and create a 4-digit PIN.
5. When macOS asks, allow notifications. To change it later, go to **System Settings → Notifications → oriole**.

You don't need the `oriole.app.tar.gz` file. It's for updates.

### Updates

**Already have oriole?** Versions 0.5.0 to 0.5.3 don't check for updates on their own. Open **Settings → About → Check for updates** once, and from 0.5.4 on oriole does it for you. For anything older, download the installer above. It keeps your sign-ins and settings.

## ✨ What's new in v0.6.2

**Messenger, ready from the start.**

| | |
| --- | --- |
| 📌 **Messenger in the sidebar** | Messenger is there from the start, before Telegram, so you don't have to add it in Settings. If you removed it, it stays away until you add it again. |
| 💬 **Messenger's own sign-in** | The Messenger add-on opens messenger.com instead of asking you to sign in to Facebook. If you already use Messenger in oriole, you may need to sign in once more. |

See the [changelog](CHANGELOG.md#v062) for the details.

## 🎨 Themes

Pick a theme under **Settings → Appearance**. It applies instantly, recolours the title bar, is remembered between launches and loads before the window appears, so there is never a flash of the wrong colours. Switching never reloads a service.

<table>
  <tr>
    <td align="center" colspan="2">
      <img src="docs/screenshots/theme-oriole.png" width="640" alt="oriole theme: warm charcoal with soft ivory text and accents">
      <br><strong>oriole</strong> · warm charcoal and soft ivory, like the app icon. The default.
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/theme-paper.png" alt="Paper theme: warm ivory with terracotta accents">
      <br><strong>Paper</strong> · warm ivory, terracotta accent
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/theme-lamplight.png" alt="Lamplight theme: warm dark graphite with amber accents">
      <br><strong>Lamplight</strong> · warm graphite, amber controls
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="docs/screenshots/theme-graphite.png" alt="Graphite theme: charcoal background with mint accents">
      <br><strong>Graphite</strong> · charcoal and mint, the default before v0.4.0
    </td>
    <td align="center" width="50%">
      <img src="docs/screenshots/theme-midnight.png" alt="Midnight theme: deep navy with a sky-blue accent">
      <br><strong>Midnight</strong> · deep navy, sky accent
    </td>
  </tr>
</table>

**Match Windows** follows your Windows light or dark mode, using oriole in dark mode and Paper in light mode, and switches live when Windows does.

<p align="center">
  <img src="docs/screenshots/settings-appearance.png" width="760" alt="The Appearance section of Settings, with a live miniature preview of each of the six theme choices">
</p>

## 🧭 Using oriole

| | |
| --- | --- |
| **Sign in on the provider's page** | oriole shows the official websites in Microsoft Edge WebView2. It needs no developer account, API key or OAuth client file. Google may limit sign-in in embedded browsers ([Google Account Help](https://support.google.com/accounts/answer/7675428)). |
| **Search oriole** | Select the search bar in the title bar and type a service, an account or an action, such as "dark", "mute" or "lock". The arrow keys move, **Enter** opens and **Esc** closes. In a narrow window the bar becomes a search button. It looks through oriole, not through your messages. |
| **Switch freely** | Service pages stay loaded while you move between them or open Settings, unless you let them sleep. A valid provider session survives a full app restart. |
| **Download files in place** | Downloads save to your Windows Downloads folder. The download button on the rail lists them, newest first, with **Open**, **Show in folder** and **Remove from list**. |
| **Keep it running** | Turn on **Close to system tray** to keep oriole running when the window closes. The tray menu offers **Open oriole**, **Do not disturb**, **Lock oriole**, **Check for updates** and **Quit oriole**. When an update is waiting, **Check for updates** becomes **Update to** the new version. |
| **See what's unread** | A small dot sits on the taskbar and tray icons while any service has something new. Turn it off under **Settings → Windows startup and tray**. |
| **Stay up to date** | oriole checks for a new version once a week and shows what's new the next time you come back to it. Choose **Update now**, **Later** or **Skip this version**. Until you update or skip it, an arrow at the top right opens the same notes. To check yourself, or to turn the weekly check off, go to **Settings → About**. |
| **Report a problem** | The cup at the top right, or **Settings → About → Report a problem**, opens a GitHub issue or an email that is already filled in. You see all of it before you send it. |
| **Start with Windows** | **Start in the tray when I sign in to Windows** launches oriole quietly, and **Load at sign-in** chooses which services preload. This needs the installed build. |
| **Opt in to alerts** | Turn on **Desktop alerts** per service in Settings. Banners say "New message" unless you turn on **Show sender and message in alerts**. Selecting one restores oriole and opens that service. The service's own notification setting and Windows notification settings must also allow it. |
| **Find in a page** | Press **Ctrl+F** in any chat or inbox to search what is on the page. **Enter** and **Shift+Enter** step through the matches, and **Esc** closes the bar. Chats load older messages as you scroll, so only what is loaded can be found. This needs a recent Microsoft Edge WebView2, which Windows keeps up to date. |
| **See what you missed** | The chat bubbles at the top right list the last 50 notifications, including those that came while alerts were off or Do not disturb was on. Select one to open its service. They are never saved to disk, and quitting oriole clears them. Closing the window to the tray doesn't. |
| **Lock it with a PIN** | You create a 4-digit PIN the first time oriole opens, and enter it each time after that. Under **Settings → Privacy and security** you can change it, lock at once, or lock after 1, 5, 15 or 60 minutes away. **Ctrl+Shift+L** locks at once from anywhere in oriole. Five wrong PINs start a short wait. |
| **If you forget the PIN** | Choose **Forgot PIN?** on the lock screen. Resetting it signs you out of every service. Your settings and downloaded files stay. |
| **Take a break** | The bell above Downloads opens the **Do not disturb** dial. Drag it to any time from 5 minutes to 12 hours, or choose until tomorrow morning or until you turn it off. Right-click the bell for a quick menu. Badges still count, and the time left shows at the top right. |
| **Save memory** | **Settings → Sleep to save memory** lets chosen services sleep when unused. They give no new badges or alerts until you open them again, so leave it off for chats you need to hear from. |
| **Use more than one account** | Right-click Discord, WhatsApp, Classroom, Slack, Gmail or Outlook in the sidebar, or open **Settings → Accounts**. You can have four of each. Each one uses memory of its own while it is loaded. Removing an account signs it out and deletes its data from this PC. |
| **Use a work or school Outlook** | Choose **Work or school** under **Settings → Accounts**. With more than one Outlook account, right-clicking its tile offers the same choice. Microsoft keeps personal and work mail on separate pages. |
| **Remove Outlook or Messenger** | Remove either one under **Settings → Services**, and add it back with **Add a service**. Removing one keeps its sign-in unless you also choose to delete its data. |
| **Make it yours** | Choose Match Windows, oriole, Paper, Lamplight, Graphite or Midnight in **Settings → Appearance**, and place the sidebar on the left, top, right or bottom. |

## 🛡️ Privacy and safety

- **Your sessions stay on your PC.** Each account has its own WebView2 profile in your local app data folder. oriole has no server and sends nothing about you anywhere. The weekly update check requests only `latest.json` from github.com, and sends nothing about you beyond what any download sends. You can turn it off.
- **You see a report before it goes.** **Report a problem** fills in what you typed, your oriole, Windows and WebView2 versions, your theme and your sidebar position. It never adds your services, accounts, messages or file names, and nothing is sent until you submit the issue or send the email yourself.
- **The PIN is a privacy lock, not encryption.** It keeps people who use your PC from reading messages in oriole. It does not protect the files in your Windows account. oriole stores only a salted hash of the PIN.
- **Links leave only when you click them.** An external link you click opens in your default browser with the full URL. A page cannot open your browser on its own, and a popup it opens without a click is blocked unless it belongs to the service, such as a sign-in window.
- **Programs are never launched.** `.exe`, `.msi`, `.bat`, `.cmd`, `.ps1`, `.vbs`, `.scr`, `.lnk` and similar downloads only ever open in their folder.
- **Clean file names.** Characters Windows rejects, reserved names such as `CON`, trailing dots and hidden text-direction characters that could disguise an extension are removed. A second copy becomes `report (1).pdf`.
- **Updates are signed.** An update installs only if its signature matches the key built into oriole.
- **The interface never handles file paths.** Open and Show in folder name a download by its id, and the app looks up the path itself.

## 🛠️ Build on Windows

oriole is built with Tauri 2, Rust, Svelte 5 and TypeScript on Microsoft Edge WebView2.

**You need** Node.js, pnpm, the Rust MSVC toolchain ([rustup](https://rustup.rs)), Visual Studio C++ Build Tools and WebView2, which ships with Windows 11.

```powershell
pnpm install --frozen-lockfile
pnpm tauri dev
```

Run the checks, then package the x64 installer from the repository root:

```powershell
pnpm check
pnpm test
cargo test --manifest-path src-tauri/Cargo.toml
pnpm tauri build --no-sign
```

The installer is written to `src-tauri/target/release/bundle/nsis/oriole_0.6.2_x64-setup.exe`. Install that build to use the Windows startup switch. `--no-sign` skips the update signature, which only a published release needs.

### Publishing a release

The weekly check and **Check for updates** read `latest.json` from the newest GitHub release. oriole installs only a file signed with your key.

1. **Once:** create the key pair, then paste the **public** key (`oriole.key.pub`) into `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`.

   ```powershell
   pnpm tauri signer generate -w "$HOME\.tauri\oriole.key"
   ```

   Keep the private key and its password out of the repository, and back them up. If you lose them, installed copies can never update again.

2. **Write what changed.** In `CHANGELOG.md`, rename the **Unreleased** heading to `## v<version>` and add the date. Group the lines under `### Added`, `### Improved` and `### Fixed`. oriole shows them in its update popup as New, Improved and Fixed, so write them for the people who use it: "Find in page with Ctrl+F" rather than "Add find.rs".

3. **Each release:** raise the version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`, then build with the key. Without the private key, this build fails.

   ```powershell
   $env:TAURI_SIGNING_PRIVATE_KEY = "$HOME\.tauri\oriole.key"
   $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = "your password"
   pnpm tauri build
   ```

   This writes `oriole_<version>_x64-setup.exe` and `oriole_<version>_x64-setup.exe.sig`.

4. **Write `latest.json`** next to them. The notes come from that version's section in `CHANGELOG.md`, unless you pass `-Notes` or `-NotesFile`:

   ```powershell
   powershell -ExecutionPolicy Bypass -File scripts/release-manifest.ps1
   ```

5. **Publish** a GitHub release tagged `v<version>` with the `.exe`, the `.sig` and `latest.json`. Drafts and pre-releases never reach the app.

<details>
<summary><strong>Testing the weekly update check without waiting a week</strong></summary>

<br>

In a debug build, `ORIOLE_UPDATE_INTERVAL_SECS` replaces both the 7 days and the 90 seconds after launch. Release builds ignore it.

```powershell
$env:ORIOLE_UPDATE_INTERVAL_SECS = "60"
pnpm tauri dev
```

For an installed build, quit oriole and change `lastSuccessMs` in `%APPDATA%\app.oriole\update-check.json`.

</details>

<details>
<summary><strong>Project map</strong></summary>

<br>

| Path | What lives there |
| --- | --- |
| `src/App.svelte`, `src/lib/components/shell/` | The shell: service rail, start screen, notices and download toast |
| `src/lib/components/settings/`, `src/lib/components/downloads/` | The Settings and Downloads panes |
| `src/app.css`, `src/lib/theme.svelte.ts` | Theme tokens and the theme store |
| `src/lib/rail.svelte.ts` | The sidebar position store |
| `src-tauri/src/webviews.rs` | Creating, showing and placing service views, and their popups |
| `src-tauri/src/links.rs`, `src-tauri/src/links/windows.rs` | Which links stay in a service, open a file window or go to the browser |
| `src-tauri/src/downloads.rs` | Download naming, history, completion and the Downloads commands |
| `src-tauri/src/services.rs` | The services and their accounts, their order, URLs and profiles |
| `src-tauri/src/addons.rs` | The services you can add and remove, and the extra accounts with their names |
| `src-tauri/src/account_menu.rs`, `src/lib/components/settings/Accounts.svelte` | Adding, naming and removing accounts, from the sidebar and in Settings |
| `src-tauri/src/lock.rs`, `src-tauri/src/reset.rs` | The PIN lock, and signing out of everything when a PIN is forgotten |
| `src-tauri/src/dnd.rs`, `src-tauri/src/clock.rs` | Do not disturb, and deadlines that survive sleep |
| `src/lib/dndDial.ts`, `src/lib/components/dnd/` | The Do not disturb dial, its scale, and the title bar's countdown |
| `src-tauri/src/find.rs`, `src/lib/find.svelte.ts` | Find in page, with WebView2's own find |
| `src-tauri/src/history.rs`, `src/lib/components/history/` | The notification history, kept in memory only |
| `src-tauri/src/sleep.rs`, `src-tauri/src/audio.rs` | Putting unused services to sleep, and noticing calls that must not be cut |
| `src/lib/palette.ts`, `src/lib/components/search/` | The search bar and the command palette, what it lists and how it ranks |
| `src/lib/cards.svelte.ts` | The cards that lie over everything, one at a time while Rust hides the page |
| `src/lib/report.svelte.ts`, `src/lib/components/support/` | The coffee button, its card and the bug report |
| `src/lib/lock.svelte.ts`, `src/lib/components/lock/` | The lock screen and PIN setup |
| `src-tauri/src/unread.rs`, `src-tauri/src/notifications/` | Unread badges and Windows alerts |
| `src-tauri/src/taskbar.rs` | The unread dot on the taskbar and tray icons |
| `src-tauri/src/desktop.rs`, `src-tauri/src/startup.rs` | Tray, close-to-tray and Windows startup |
| `src-tauri/src/appearance.rs` | The saved theme and sidebar position, and the native title bar colours |
| `src-tauri/src/updates.rs`, `src-tauri/src/update_schedule.rs` | Checking for, verifying and installing updates, and when to check and to show one |
| `src/lib/updates.svelte.ts`, `src/lib/components/updates/` | The update popup and the title bar's update button |
| `src-tauri/src/outside.rs` | The few pages oriole itself opens, and the text of a problem report |
| `src-tauri/src/trace.rs` | The opt-in link and download trace |
| `src-tauri/src/migrate.rs` | Moving Messaging's sign-ins, settings and startup entry over to oriole |
| `src-tauri/windows/installer-hooks.nsh` | The installer step that offers to remove Messaging |
| `src/lib/brand.ts`, `src/lib/components/brand/` | The app's name and tagline, and the oriole mark |
| `docs/brand/` | Icon and mark sources, colours and usage rules |
| [`docs/DESIGN.md`](docs/DESIGN.md) | Design rules: motion, loading, the rail, type, corners and contrast |
| `scripts/installer-art.ps1` | Renders the installer's header and sidebar images |
| `scripts/release-manifest.ps1` | Writes `latest.json` for a release |

</details>

## 🍎 Build on macOS

The Mac version is a preview. It's the same app on Apple's WebKit, for macOS 14 or later, on both Apple silicon and Intel.

**You need** the Xcode Command Line Tools (`xcode-select --install`), Node.js, pnpm and Rust ([rustup](https://rustup.rs)) with both Mac targets:

```bash
rustup target add aarch64-apple-darwin x86_64-apple-darwin
pnpm install --frozen-lockfile
pnpm tauri dev
```

Notifications need a packaged app, so they're off in `pnpm tauri dev`. To try them, build with `pnpm tauri build --debug --bundles app` and open the app from its folder.

Run the checks, then package one app for both kinds of Mac:

```bash
pnpm check
pnpm test
cargo test --manifest-path src-tauri/Cargo.toml
pnpm tauri build --target universal-apple-darwin
```

The app and the disk image are written to `src-tauri/target/universal-apple-darwin/release/bundle/`, in `macos` and `dmg`. If the disk image step fails, run the build again with `CI=true` in front, which skips the layout of its window.

Mac settings are in `src-tauri/tauri.macos.conf.json`, which Tauri adds to `tauri.conf.json` on a Mac only. The build is signed ad hoc, without an Apple certificate. macOS blocks it the first time it's opened, until you allow it under **System Settings → Privacy & Security → Open Anyway**.

For updates, pack the app the way the updater expects it, then sign the archive with the same key as the Windows installer:

```bash
COPYFILE_DISABLE=1 tar -czf oriole.app.tar.gz -C src-tauri/target/universal-apple-darwin/release/bundle/macos oriole.app
pnpm tauri signer sign -f <path to oriole.key> -p <password> oriole.app.tar.gz
```

Add the archive to the release, and `darwin-aarch64` and `darwin-x86_64` entries to `latest.json`. Both have the archive's address and the contents of `oriole.app.tar.gz.sig`. `scripts/release-manifest.ps1` writes only the Windows entry. Without Mac entries, oriole on a Mac says it's up to date.

## 🩺 Troubleshooting

<details>
<summary><strong>A link, popup or download does not behave as expected</strong></summary>

<br>

oriole can print every popup, navigation and download decision to a console. Debug builds (`pnpm tauri dev`) always do. For an installed build, run it from a terminal with the trace switched on:

```powershell
$env:ORIOLE_DEBUG_LINKS = "1"
& "$env:LOCALAPPDATA\oriole\oriole.exe"
```

Each line starts with `[links]` and names the view, the URL and the decision, for example `-> Create svc-discord-popup-1 (file window)`. `data:` URLs are shortened, and nothing is written to disk. Debug builds also allow DevTools in service views and popups.

</details>

<details>
<summary><strong>No update popup appears</strong></summary>

<br>

oriole checks once a week, and shows the popup when you come back to its window, not while you are using it. It also waits while **Do not disturb** is on. In **Settings → About**, see when it last checked, whether **Check for updates automatically** is on, and whether you skipped the version. **Check for updates** there always checks at once.

</details>

<details>
<summary><strong>A service shows no new badges or alerts</strong></summary>

<br>

It may be asleep. Open it to wake it, or turn its switch off under **Settings → Sleep to save memory**. For alerts, also check **Desktop alerts** under **Settings → Services**, and that **Do not disturb** is off.

</details>

<details>
<summary><strong>Google will not let me sign in</strong></summary>

<br>

Google may block sign-in in embedded browsers, and some schools disable it. Gmail and Classroom then cannot be used inside oriole. See [Google Account Help](https://support.google.com/accounts/answer/7675428).

</details>

<details>
<summary><strong>The startup switch is disabled</strong></summary>

<br>

Windows startup registration only works in the installed build. Build and install `oriole_0.6.2_x64-setup.exe` as shown in [Build on Windows](#-build-on-windows).

</details>

<details>
<summary><strong>oriole says it is moving your sign-ins from Messaging</strong></summary>

<br>

oriole moves Messaging's folders the first time it opens, and it can't while Messaging is running. Right-click Messaging's icon in the tray, choose **Quit**, then open oriole again. Nothing is lost in the meantime: the folders stay exactly where they were until the move succeeds.

</details>

## 📜 Release history

The [changelog](CHANGELOG.md) has every release in full, including the original v0.1 milestones. Versions before v0.4.0 were released as Messaging.

<details>
<summary><strong>v0.6.1</strong> · Search from the title bar, and Ctrl+Shift+L to lock</summary>

<br>

**One box for everything in oriole.**

| | |
| --- | --- |
| ⌨️ **Search from the title bar** | Jump to any service or account, or run any action, such as turning on Do not disturb or changing the theme. |
| 🔒 **Lock with Ctrl+Shift+L** | It works from anywhere in oriole, also while you are in a chat. |
| 🐞 **Report a bug from the title bar** | The cup at the top right opens a GitHub issue or an email that is already filled in. |
| 💬 **A new icon for notification history** | Two chat bubbles instead of a clock. |

See the [changelog](CHANGELOG.md#v061) for the details.

</details>

<details>
<summary><strong>v0.6.0</strong> · More than one account, and a Do not disturb dial</summary>

<br>

**More than one account, and a dial for Do not disturb.**

| | |
| --- | --- |
| 👥 **More than one account** | Right-click Discord, WhatsApp, Classroom, Slack, Gmail or Outlook in the sidebar and choose **Add another account**. Each one has its own tile, badge, alerts and sign-in, up to four per service. |
| 🏷️ **Names that make sense** | Name an account under **Settings → Accounts**, such as Work or School. Its alerts and history use that name. |
| 🌙 **Do not disturb with a dial** | Click the bell and drag to any time from 5 minutes to 12 hours. You can change it while it's on. |
| ⏳ **The time left, always in view** | While Do not disturb is on, the top right corner counts down. |

Only have one account of each? Nothing changes, and you stay signed in everywhere.

See the [changelog](CHANGELOG.md#v060) for the details.

</details>

<details>
<summary><strong>v0.5.4</strong> · Weekly update checks and problem reports</summary>

<br>

**oriole finds its own updates, and stays quiet about it.**

| | |
| --- | --- |
| 🗓️ **Checks once a week** | oriole looks for a new version by itself. You hear nothing when there is none. Turn it off under **Settings → About**. |
| ✨ **What's new, at a calm moment** | A popup lists what is new, improved and fixed. It waits until you come back to oriole, and stays away during Do not disturb and while oriole is locked. |
| ⬆️ **You decide** | Choose **Update now**, **Later** or **Skip this version**. Nothing downloads until you choose Update now. |
| 🐞 **Report a problem** | **Settings → About** opens a GitHub issue or an email that is already filled in. |

<p align="center">
  <img src="docs/screenshots/update-popup.png" width="760" alt="The update popup in the oriole theme: oriole 0.5.4 is ready, from 0.5.3, with a list of what is new and the choices Update now, Later and Skip this version">
</p>

See the [changelog](CHANGELOG.md#v054) for the details.

</details>

<details>
<summary><strong>v0.5.3</strong> · Find in page and notification history</summary>

<br>

**Find anything on the page, and see what you missed.**

| | |
| --- | --- |
| 🔎 **Find in page** | Press **Ctrl+F** in any chat or inbox. Every match is highlighted, and **Enter** steps through them. |
| 🎯 **Narrow it down** | **Match case** and **Whole word** are in the find bar, next to a count of the matches. |
| 🕘 **Notification history** | The clock button at the top right lists your last 50 notifications, including those that came during Do not disturb. |
| 🧹 **Nothing is saved** | The history is kept in memory only. Quitting oriole clears it, and it can't be opened while oriole is locked. |

See the [changelog](CHANGELOG.md#v053) for the details.

</details>

<details>
<summary><strong>v0.5.2</strong> · Sleep to save memory</summary>

<br>

**Use less memory, without closing anything.**

| | |
| --- | --- |
| 💤 **Sleep to save memory** | Under **Settings → Sleep to save memory**, choose which services may sleep after 5, 15, 30 or 60 minutes without use. |
| 📝 **Your place is kept** | The page isn't closed or reloaded. Drafts and open chats are still there when you open the service again. |
| 🔔 **Alerts wait while it sleeps** | A sleeping service gives no new badges or alerts, so every service stays awake unless you choose otherwise. |
| 📞 **In use means awake** | A service doesn't sleep while it is open, playing sound, using the microphone, saving a file or showing a pop-up window. |

In a test with four signed-out services loaded, oriole went from 880 MB of memory to 111 MB once all four were asleep. Signed-in services will differ.

See the [changelog](CHANGELOG.md#v052) for the details.

</details>

<details>
<summary><strong>v0.5.1</strong> · PIN lock, Do not disturb and optional services</summary>

<br>

**Keep oriole to yourself, and quiet when you need it.**

| | |
| --- | --- |
| 🔒 **PIN lock** | oriole asks for a 4-digit PIN when it opens. You create it the first time you open this version. It can also lock from the tray, or after time away. |
| 🔕 **Do not disturb** | A bell above Downloads holds back alerts and mutes services for as long as you choose. Badges still update. |
| 📬 **Optional services** | Add Outlook or Messenger under **Settings → Services**. Messenger is no longer in the sidebar by default, but you stay signed in. |
| 🎨 **Slower colour fill** | A service's icon now takes 2 seconds to fill with its colour the first time it opens. |

See the [changelog](CHANGELOG.md#v051) for the details.

</details>

<details>
<summary><strong>v0.5.0</strong> · Unread dot, updates and a movable sidebar</summary>

<br>

**Know what's waiting, and update in place.**

| | |
| --- | --- |
| 🟠 **Unread dot** | A small amber dot on the taskbar and tray icons tells you a service has something new. You can turn it off in Settings. |
| ⬆️ **Check for updates** | Find, verify and install a new version from **Settings → About** or the tray menu. This starts with 0.5.0, so install this version by hand once. |
| 📐 **A sidebar that moves** | Put it on the left, top, right or bottom under **Settings → Appearance**. |
| 🎨 **Icons that fill with colour** | A service's icon fills with its colour the first time it opens, and bounces once under the pointer. |
| 🔡 **oriole, in lowercase** | The name is now written the same way everywhere. Your sign-ins, settings and theme stay as they were. |

See the [changelog](CHANGELOG.md#v050) for the details.

</details>

<details>
<summary><strong>v0.4.1</strong> · Design polish</summary>

<br>

**A calmer, steadier oriole.** No new features to learn: the same app, with motion, wording and small details tidied up.

| | |
| --- | --- |
| ⭕ **One loading ring** | The ring from the icon's chat bubble is now the only loading indicator. It appears only if loading takes longer than a moment, so quick opens never flash. |
| 🖱️ **Every click counts** | Settings switches change the moment you click them, even while another one is saving. A failed save puts back only that switch. |
| 🪟 **Feels like Windows** | The title bar dims when oriole is in the background, buttons show the normal arrow pointer, and switching between Paper and a dark theme crossfades instead of flashing. |
| 📄 **Readable details** | Long file names keep their extension, small muted text is easier to read in oriole and Paper, and errors say what failed in plain words, with **Try again** where it helps. |

See the [changelog](CHANGELOG.md#v041) for the details, and [`docs/DESIGN.md`](docs/DESIGN.md) for the design rules behind them.

</details>

<details>
<summary><strong>v0.4.0</strong> · Messaging is now Oriole</summary>

<br>

**Messaging is now Oriole.** Same eight services, with a new name, a new icon and a calmer look.

| | |
| --- | --- |
| 🐦 **The name** | Oriole, everywhere Windows shows it: title bar, taskbar, Start menu, tray, notifications and Apps & features. |
| 🪟 **Its own title bar** | The mark, the name and the open service sit at the top left, above a slightly wider rail. |
| 🪶 **The icon** | A soft ivory bird on a round chat bubble, on a warm charcoal tile, with a tuned version for small sizes such as the tray. |
| 🎨 **The Oriole theme** | Warm charcoal and soft ivory, taken from the icon. It is the new default and Match Windows' dark choice. A theme you already chose is kept. |
| 📦 **Your data comes along** | On first launch Oriole moves Messaging's sign-ins, settings, theme and Downloads list into its own folders, in one step and without copying. If Messaging is still running, Oriole asks you to quit it first. |

See the [changelog](CHANGELOG.md#v040) for the details.

</details>

<details>
<summary><strong>v0.3.3</strong> · Desktop notifications that arrive (released as Messaging)</summary>

<br>

**Desktop notifications that actually arrive.** Discord, WhatsApp, Telegram and Gmail banners now pop up while Messaging is in the background, each with the service's logo and a chat or mail sound. A new Settings switch, off by default, shows the sender and the start of the message. See the [changelog](CHANGELOG.md#v033) for what was wrong.

> [!TIP]
> Some services keep their own notification switch. In Messaging, turn on Discord's **User Settings → Notifications → Enable Desktop Notifications** and Gmail's **Settings → General → Desktop notifications**.

</details>

<details>
<summary><strong>v0.3.2</strong> · Unread badges for more services (released as Messaging)</summary>

<br>

**Unread badges for more services.** The sidebar now shows unread counts for Discord, Gmail work and school accounts, and Slack, as it already did for WhatsApp. Counts over 99 show as **99+**. See the [changelog](CHANGELOG.md#v032) for details.

</details>

<details>
<summary><strong>v0.3.1</strong> · Attachments download when clicked, and a redesigned shell with five themes (released as Messaging)</summary>

<br>

v0.3.1 brings two things: **attachments that download when you click them**, and **a redesigned shell with five themes**.

#### 📎 Attachments download when you click them

In v0.3.0, clicking a PDF or any other attachment in Discord did nothing: no window, no file, no row in the Downloads pane. Now the file saves to your Windows Downloads folder and shows up in the pane, with no stray window left behind. A file the site shows instead of downloading, such as an image, opens in a Messaging window.

```mermaid
flowchart LR
    A["Click an attachment"] --> B{"A real click to the<br/>service's file host?"}
    B -- "no" --> X["Scripted popups stay blocked.<br/>External links open in your browser."]
    B -- "yes" --> C["Hidden Messaging window"]
    C -- "site shows the file" --> D["Window appears<br/>with the document"]
    C -- "site sends a download" --> E["Saving… in Downloads"]
    E -- "file arrives on disk" --> F["✓ Done<br/>window closes"]
```

<details>
<summary><strong>What was wrong, and how it was fixed</strong></summary>

<br>

Two separate faults stacked on top of each other, and fixing them uncovered two more.

| # | What went wrong | How it was fixed |
| :-: | --- | --- |
| 1 | **The click never reached WebView2.** `tauri-plugin-opener` adds a click script to every webview by default, service views included. It cancelled every `target="_blank"` link and tried to pass it to the app over IPC, which service views may not use. Discord attachment links are `target="_blank"` links, so each click was silently dropped. | The script is turned off with `open_js_links_on_click(false)`. The shell never used it, and Messaging routes links with its own rules in `links.rs`. |
| 2 | **The attachment's window was refused.** Discord opens an attachment in a new window on `cdn.discordapp.com`. The popup rules refused windows to file hosts for Discord, WhatsApp and Telegram. | Each service now has a named list of attachment hosts. A deliberate click to one of them, or to a `blob:` file made by the service's own page, opens a hidden service window, shown only if it displays a document. |
| 3 | **Downloads stuck on Saving.** When a window opens only to fetch a file, Chromium closes it and hands the download to the page that opened it. WebView2 then never reports that the download finished. | The hidden window is kept until the file arrives at the path Messaging chose. WebView2 writes to a temporary file and renames it on completion, so the file's arrival marks the download done. The window then closes. |
| 4 | **A second Downloads panel.** WebView2's own Downloads panel opened over the service whenever a download was handed back. | It is closed as soon as it opens. Messaging has its own Downloads pane. |

**How it was found.** v0.3.1 adds a trace of every popup, navigation and download decision. With it switched on, real clicks on attachments in a signed-in Discord showed each fault in turn, starting with a click that produced no event at all. See [Troubleshooting](#-troubleshooting) to switch it on.

**Checked** in signed-in Discord: clicking a file name, clicking its Download icon, saving the same file twice, and saving an archive after Discord's own warning. A Gmail attachment and a WhatsApp document saved from the chat still work. WhatsApp documents that open a window first use the same new path but have not been checked on their own yet.

</details>

#### 🖌️ A calmer, clearer shell

Everything Messaging draws itself has been redesigned. Service pages are untouched and keep their own look.

| Area | What changed |
| --- | --- |
| **Rail** | Clear hover, pressed, selected and focus states, a ring while a service opens, unread badges with a cut-out ring, and a progress ring on Downloads while files are saving. |
| **Start screen** | With nothing selected, a grid of all eight services. Opening a service shows a spinner until its page appears. |
| **Notices** | Errors appear above the page with a **Retry** button. The download strip offers **Open**, **Show in folder** or **Show downloads**, and pauses its 8 second countdown while you hover or focus it. |
| **Settings** | Cards for Appearance, Windows startup and tray, Services and About. Switches respond instantly and roll back if saving fails. |
| **Downloads** | Grouped under Today, Yesterday and Earlier, with file-type icons, relative times, a row menu, and a clear badge on programs, which only ever open in their folder. |

Every pane works from a 520 px window up to full screen. Everything is reachable by keyboard with a visible focus ring, and the shell respects Windows high contrast and reduced-motion settings.

</details>

<details>
<summary><strong>v0.3.0</strong> · Downloads, inside Messaging (released as Messaging)</summary>

<br>

Before v0.3, clicking a download link inside a service did nothing. v0.3.0 saves files straight to your Windows Downloads folder and keeps track of them.

| | What you get |
| --- | --- |
| **Rail button** | A download arrow above the Settings gear, with a badge counting downloads in progress. |
| **Downloads pane** | Opens like Settings, newest first. Each row shows the file name, its service and its state. |
| **Actions** | **Open**, **Show in folder** and **Remove** on every row, plus **Clear finished**. Remove only takes the row off the list. |
| **Finish toast** | A short banner when a file finishes. Click it to open the file. |
| **History** | Saved between launches. A download interrupted by closing the app is marked done if its file arrived, otherwise failed. |

</details>

<details>
<summary><strong>v0.2.1</strong> · External links open in the default browser (released as Messaging)</summary>

<br>

External web links from Discord and the other services open in your Windows default browser with the full URL, while Messaging keeps the current page, its draft and its scroll position. If Discord asks you to confirm a destination, choose **Open Link**.

</details>

<details>
<summary><strong>v0.2.0</strong> · New shell, Settings pane, Messenger and Gmail (released as Messaging)</summary>

<br>

| Area | What changed |
| --- | --- |
| **Window and navigation** | A compact 64 px rail, a native Windows title that follows the selection, and full-name tooltips for mouse and keyboard. |
| **Settings** | A dedicated pane with Windows startup and tray controls plus **Load at sign-in** and **Desktop alerts** switches for each eligible service. **Esc** returns to the service. |
| **Messenger** | [Messenger](https://www.messenger.com/) in its own persistent profile. |
| **Gmail** | [Gmail](https://mail.google.com/) with Google's account chooser, in a profile separate from Classroom's. |

</details>

<details>
<summary><strong>v0.1.0</strong> · The first eight-service build (released as Messaging)</summary>

<br>

See the [v0.1 milestones in the changelog](CHANGELOG.md#v010) and the [v0.1 README](https://github.com/rifatpriyo/oriole/blob/0197ffa/README.md).

</details>

## 📄 License

oriole includes code from a product under the MIT License. See [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). Service names and icons belong to their respective owners and are used only to identify each service.

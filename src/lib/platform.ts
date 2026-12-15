// Where oriole runs, and the words that depend on it. Rust says so before the
// page loads, on a Mac only (chrome.rs). Without that it is Windows, and
// everything is as it always was.

type Mac = {
  /** What a double-click on a title bar does, from System Settings. Empty: zoom. */
  doubleClick: string;
};

const mac = (globalThis as { __ORIOLE_MAC__?: Mac }).__ORIOLE_MAC__;

export const isMac = mac !== undefined;
export const titleBarDoubleClick = mac?.doubleClick ?? '';

const WINDOWS_WORDS = {
  tagline: 'Your messaging, mail and classroom services in one calm Windows app.',
  matchSystem: 'Match Windows',
  matchSystemHelp: 'Follows Windows: oriole when dark, Paper when light',
  titleBar: 'window caption',
  startup: 'Windows startup and tray',
  startupHelp: 'Choose what happens when you close the window or sign in to Windows.',
  closeToTray: 'Close to system tray',
  closeToTrayHelp: 'oriole keeps running in the tray when you close the window.',
  trayUnavailable: 'System tray unavailable',
  startInTray: 'Start in the tray when I sign in to Windows',
  startInTrayHelp: 'Opens quietly at sign-in and loads the services you choose below.',
  startupChangeFailed: 'Could not change startup registration.',
  openStartupSettings: 'Open Startup apps',
  unreadDot: 'Show an unread dot on the taskbar icon',
  unreadDotHelp: "A small dot appears on oriole's taskbar icon when any service has something new.",
  pinHelp: "Asks for your PIN when oriole opens, so people using this PC can't read your messages.",
  autoLockHelp:
    'Away means another app is in front, or oriole is minimised or in the tray. If you choose a time, oriole also locks when you lock Windows.',
  servicesHelp: 'Selected services load when oriole starts at Windows sign-in.',
  loadAtStartup: 'Load at sign-in',
  previewsHelp:
    'Alerts show who wrote and the start of their message. Windows keeps them in its notification centre, and anyone who can see your screen can read them. When off, alerts only say “New message”.',
  alertsBlocked: '',
  removeAccount: "You'll be signed out, and its data on this PC is deleted.",
  showInFolder: 'Show in folder',
  opensInFolder: 'Program · opens in folder',
  systemVersions: 'Windows and WebView2 versions',
  findKeyword: 'ctrl f',
  lockAria: 'Control+Shift+L',
};

const MAC_WORDS: typeof WINDOWS_WORDS = {
  tagline: 'Your messaging, mail and classroom services in one calm Mac app.',
  matchSystem: 'Match macOS',
  matchSystemHelp: 'Follows macOS: oriole when dark, Paper when light',
  titleBar: 'title bar',
  startup: 'Startup and menu bar',
  startupHelp: 'Choose what happens when you close the window or log in to your Mac.',
  closeToTray: 'Close to the menu bar',
  closeToTrayHelp: 'oriole keeps running when you close the window. Open it again from the Dock or the menu bar.',
  trayUnavailable: 'Menu bar icon unavailable',
  startInTray: 'Start hidden when I log in to my Mac',
  startInTrayHelp: 'Opens quietly at login and loads the services you choose below.',
  startupChangeFailed: 'Could not change whether oriole opens at login.',
  openStartupSettings: 'Open Login Items',
  unreadDot: 'Show a Dock badge for unread messages',
  unreadDotHelp: "A small dot appears on oriole's icon in the Dock and the menu bar when any service has something new.",
  pinHelp: "Asks for your PIN when oriole opens, so people using this Mac can't read your messages.",
  autoLockHelp:
    'Away means another app is in front, or oriole is minimised or hidden. If you choose a time, oriole also locks when your Mac locks or goes to sleep.',
  servicesHelp: 'Selected services load when oriole starts at login.',
  loadAtStartup: 'Load at login',
  previewsHelp:
    'Alerts show who wrote and the start of their message. macOS keeps them in Notification Center, and anyone who can see your screen can read them. When off, alerts only say “New message”.',
  alertsBlocked: 'macOS is holding back alerts from oriole. Allow them in System Settings.',
  removeAccount: "You'll be signed out, and its data on this Mac is deleted.",
  showInFolder: 'Show in Finder',
  opensInFolder: 'Program · opens in Finder',
  systemVersions: 'macOS and WebKit versions',
  findKeyword: 'cmd f',
  lockAria: 'Meta+Shift+L',
};

export const words = isMac ? MAC_WORDS : WINDOWS_WORDS;

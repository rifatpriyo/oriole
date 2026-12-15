import { words } from './platform';

/** The services themselves. Anything about a kind of service, such as its icon, goes by this. */
export type BaseServiceId = 'telegram' | 'discord' | 'whatsapp' | 'classroom' | 'slack' | 'teams' | 'messenger' | 'gmail' | 'outlook';
/** Services that can have several accounts. */
export type AccountServiceId = Extract<BaseServiceId, 'discord' | 'whatsapp' | 'classroom' | 'slack' | 'gmail' | 'outlook'>;
/**
 * One account of a service, as Rust names it. The first one has the service's own
 * id, and the others add their slot, as in "gmail-2".
 */
export type ServiceId = BaseServiceId | `${AccountServiceId}-${2 | 3 | 4}`;
/** Services that people can add and remove. Outlook is there from the start. */
export type AddonId = Extract<BaseServiceId, 'messenger' | 'outlook'>;
export type Addon = { id: AddonId; name: string; added: boolean };
export type OutlookAccount = 'personal' | 'work';
type ClassroomId = Extract<ServiceId, `classroom${string}`>;
export type ConfigurableServiceId = Exclude<ServiceId, ClassroomId>;

/** Where an account stands among the accounts of its service. */
export type Account = {
  /** Names its profile folder, so it never changes. */
  slot: number;
  /** From 1, with no gaps. This is the number people see. */
  position: number;
  count: number;
  nickname: string | null;
  /** What it is called without a nickname. */
  defaultName: string;
  /** Which of Outlook's addresses it opens. Null for other services. */
  outlook: OutlookAccount | null;
};

type Common = { name: string; supportsAccounts: boolean; account: Account };
export type Service =
  | (Common & { id: ConfigurableServiceId; supportsPreferences: true })
  | (Common & { id: ClassroomId; supportsPreferences: false });

export type Selection = {
  active: ServiceId | null;
  settingsOpen: boolean;
  downloadsOpen: boolean;
  /** The notification history covers the service, because it has no room beside it. */
  historyOpen: boolean;
  error: string | null;
};

export type Overlay = 'settings' | 'downloads' | 'history';

export type DownloadState = 'saving' | 'done' | 'failed';

export type Download = {
  id: string;
  serviceId: ServiceId;
  fileName: string;
  path: string;
  url: string;
  state: DownloadState;
  startedAt: number;
  finishedAt: number | null;
  opensInFolder: boolean;
};

/** The service an account belongs to: "gmail" for "gmail-2". */
export function baseService(id: ServiceId): BaseServiceId {
  return id.replace(/-\d+$/, '') as BaseServiceId;
}

export function serviceIcon(id: ServiceId) {
  return `/service-icons/${baseService(id)}.svg`;
}

/** The most accounts a service can have. Rust enforces it (services.rs). */
export const MAX_ACCOUNTS = 4;

/** What was chosen in the menu on a service's tile (account_menu.rs). */
export type ServiceMenuChoice = { account: ServiceId; action: 'add' | 'rename' | 'remove' | OutlookAccount };

/** The sections of Settings, by the first part of their heading's id. */
export const SETTINGS_SECTIONS = [
  { id: 'appearance', name: 'Appearance' },
  { id: 'windows', name: words.startup },
  { id: 'privacy', name: 'Privacy and security' },
  { id: 'dnd', name: 'Do not disturb' },
  { id: 'services', name: 'Services' },
  { id: 'accounts', name: 'Accounts' },
  { id: 'sleep', name: 'Sleep to save memory' },
  { id: 'about', name: 'About' },
] as const;
export type SettingsSection = (typeof SETTINGS_SECTIONS)[number]['id'];

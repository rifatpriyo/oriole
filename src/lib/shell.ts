export type ServiceId = 'telegram' | 'discord' | 'whatsapp' | 'classroom' | 'slack' | 'teams' | 'messenger' | 'gmail' | 'outlook';
/** Services that people can add and remove. Outlook is there from the start. */
export type AddonId = Extract<ServiceId, 'messenger' | 'outlook'>;
export type Addon = { id: AddonId; name: string; added: boolean };
export type OutlookAccount = 'personal' | 'work';
export type ConfigurableServiceId = Exclude<ServiceId, 'classroom'>;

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
  | (Common & { id: 'classroom'; supportsPreferences: false });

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

export function serviceIcon(id: ServiceId) {
  return `/service-icons/${id}.svg`;
}

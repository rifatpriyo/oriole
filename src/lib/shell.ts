export type ServiceId = 'telegram' | 'discord' | 'whatsapp' | 'classroom' | 'slack' | 'teams' | 'messenger' | 'gmail' | 'outlook';
/** Services that people can add and remove. Outlook is there from the start. */
export type AddonId = Extract<ServiceId, 'messenger' | 'outlook'>;
export type Addon = { id: AddonId; name: string; added: boolean };
export type OutlookAccount = 'personal' | 'work';
export type ConfigurableServiceId = Exclude<ServiceId, 'classroom'>;

export type Service =
  | { id: ConfigurableServiceId; name: string; supportsPreferences: true }
  | { id: 'classroom'; name: string; supportsPreferences: false };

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

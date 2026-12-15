// Where Settings should land when something elsewhere asked for one account's row
// or for a section.
import type { ServiceId, SettingsSection } from './shell';

export type AccountTarget = {
  account: ServiceId;
  /** The field or the question that gets the keyboard. */
  focus: 'name' | 'remove';
};

class Landing {
  /** Set before Settings opens, and cleared by the row it is about. */
  target = $state<AccountTarget | null>(null);
  /** The same for a section, cleared by Settings. */
  section = $state<SettingsSection | null>(null);
}

export const landing = new Landing();

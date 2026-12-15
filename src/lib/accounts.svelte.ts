// Where Settings should land when a menu elsewhere asked for one account's row.
import type { ServiceId } from './shell';

export type AccountTarget = {
  account: ServiceId;
  /** The field or the question that gets the keyboard. */
  focus: 'name' | 'remove';
};

class Landing {
  /** Set before Settings opens, and cleared by the row it is about. */
  target = $state<AccountTarget | null>(null);
}

export const landing = new Landing();

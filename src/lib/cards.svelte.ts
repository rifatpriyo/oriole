// The cards that lie over everything: the command palette, the bug report and
// support card, and the Do not disturb dial. Nothing the shell draws can float
// over a service page, so Rust hides the page before a card appears, and brings
// it back once the card has gone. App.svelte shows one at a time.
import { invoke } from '@tauri-apps/api/core';

export class Card {
  /** Whether it is drawn. */
  open = $state(false);
  /** Whether it is fading out. */
  leaving = $state(false);
  /** From asking for it until it has gone and the service page is back. */
  busy = $state(false);
  /** Asked for, but not drawn yet. */
  asking = false;
  /** Nothing under it can be used meanwhile. */
  covers = $derived(this.open || this.leaving);

  /** The command that tells Rust whether it is open. */
  #command: string;
  /** Locking outdates an answer that is still on its way. */
  #asked = 0;

  constructor(command: string) {
    this.#command = command;
  }

  /** Asks Rust to hide the service page, then draws the card where it was. */
  async show() {
    if (this.busy) return;
    const mine = ++this.#asked;
    this.busy = true;
    this.asking = true;
    try {
      await invoke(this.#command, { open: true });
      if (mine === this.#asked) this.open = true;
    } catch (cause) {
      if (mine !== this.#asked) return;
      this.busy = false;
      throw cause;
    } finally {
      if (mine === this.#asked) this.asking = false;
    }
  }

  /** It starts to leave. `gone` is for when it has. */
  hide() {
    if (!this.open) return;
    this.leaving = true;
    this.open = false;
  }

  /** It has gone: the service page may come back, unless another card took its place. */
  async gone() {
    const mine = this.#asked;
    this.leaving = false;
    try {
      await invoke(this.#command, { open: false });
    } finally {
      if (mine === this.#asked) this.busy = false;
    }
  }

  /** oriole locked, which closed it. */
  reset() {
    this.#asked += 1;
    this.open = false;
    this.leaving = false;
    this.busy = false;
    this.asking = false;
  }
}

class Palette extends Card {
  /** The ids of what was chosen lately, newest first. Forgotten when oriole quits. */
  recent = $state.raw<readonly string[]>([]);

  remember(id: string) {
    this.recent = [id, ...this.recent.filter((other) => other !== id)].slice(0, 10);
  }
}

class Support extends Card {
  /** Where the keyboard starts: on the bug report, or on the coffee. */
  start: 'report' | 'coffee' = 'report';
}

export const palette = new Palette('set_palette_open');
export const support = new Support('set_support_open');
export const dial = new Card('set_dnd_dial_open');

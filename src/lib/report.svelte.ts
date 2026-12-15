// A bug report being written, in About and on the title bar's card. Rust writes
// the report itself and opens it in the browser or the mail app (outside.rs).
// Nothing is sent from here.
import { invoke } from '@tauri-apps/api/core';
import { onDestroy } from 'svelte';

/** Rust shortens what is longer. */
export const LONGEST_SUMMARY = 200;

export type ReportKind = 'issue' | 'email';

/** The older way to copy, for when the clipboard can't be written to directly. */
function copyOldWay(text: string) {
  const focused = document.activeElement;
  const field = document.createElement('textarea');
  field.className = 'sr-only';
  field.value = text;
  document.body.append(field);
  field.select();
  const done = document.execCommand('copy');
  field.remove();
  if (focused instanceof HTMLElement) focused.focus({ preventScroll: true });
  if (!done) throw new Error('not copied');
}

/** Made by the component that shows it, and gone with it. */
export class Report {
  summary = $state('');
  error = $state('');
  copied = $state(false);
  #timer: ReturnType<typeof setTimeout> | undefined;

  constructor() {
    onDestroy(() => clearTimeout(this.#timer));
  }

  /** Whether it opened. The summary stays until then. */
  async open(kind: ReportKind) {
    this.error = '';
    try {
      await invoke('open_link', { target: { kind, summary: this.summary } });
      return true;
    } catch (cause) {
      this.error = String(cause);
      return false;
    }
  }

  async copy() {
    this.error = '';
    clearTimeout(this.#timer);
    try {
      const details = await invoke<string>('report_details');
      await navigator.clipboard.writeText(details).catch(() => copyOldWay(details));
      this.copied = true;
      this.#timer = setTimeout(() => (this.copied = false), 1500);
    } catch {
      this.copied = false;
      this.error = 'Could not copy the details.';
    }
  }
}

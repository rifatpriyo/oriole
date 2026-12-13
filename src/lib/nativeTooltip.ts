// A tooltip for controls outside the rail: the same native Win32 popup, so it
// can sit over a service page, which HTML can't. Use it as `use:tooltip={text}`.
import { invoke } from '@tauri-apps/api/core';
import type { Action } from 'svelte/action';
import { tooltipDelay } from './tooltipDelay';

/** Long enough to cross the gap to the next control without the tooltip blinking. */
const MOVE_GRACE = 80;

// Only one tooltip shows at a time, whichever control it belongs to.
let owner: HTMLElement | undefined;
let showing = false;
let hiddenAt: number | null = null;
let timer: ReturnType<typeof setTimeout> | undefined;

function send(tooltip: object | null) {
  void invoke('set_rail_tooltip', { tooltip }).catch(console.error);
}

function show(node: HTMLElement, text: string) {
  if (!node.isConnected) return;
  const { left, top, right, bottom } = node.getBoundingClientRect();
  send({ text, left, top, right, bottom, placement: 'below' });
  showing = true;
}

/** A reset also makes the next one wait again. */
function hide(reset: boolean) {
  clearTimeout(timer);
  if (showing) send(null);
  hiddenAt = reset ? null : showing ? Date.now() : hiddenAt;
  showing = false;
  owner = undefined;
}

export const tooltip: Action<HTMLElement, string> = (node, initial) => {
  let text = initial;

  function arrive(keyboard: boolean) {
    clearTimeout(timer);
    owner = node;
    const delay = tooltipDelay({ showing, hiddenAt }, Date.now(), keyboard);
    if (delay === 0) show(node, text);
    else timer = setTimeout(() => show(node, text), delay);
  }

  function leave() {
    if (owner !== node) return;
    clearTimeout(timer);
    timer = setTimeout(() => hide(false), MOVE_GRACE);
  }

  const enter = (event: PointerEvent) => {
    if (event.pointerType !== 'touch') arrive(false);
  };
  const focus = () => {
    if (node.matches(':focus-visible')) arrive(true);
  };
  const dismiss = () => {
    if (owner === node) hide(true);
  };
  const key = (event: KeyboardEvent) => {
    if (event.key === 'Escape') dismiss();
  };

  node.addEventListener('pointerenter', enter);
  node.addEventListener('pointerleave', leave);
  node.addEventListener('focus', focus);
  node.addEventListener('blur', leave);
  node.addEventListener('pointerdown', dismiss);
  node.addEventListener('click', dismiss);
  node.addEventListener('keydown', key);
  window.addEventListener('blur', dismiss);

  return {
    update(next) {
      text = next;
    },
    destroy() {
      dismiss();
      node.removeEventListener('pointerenter', enter);
      node.removeEventListener('pointerleave', leave);
      node.removeEventListener('focus', focus);
      node.removeEventListener('blur', leave);
      node.removeEventListener('pointerdown', dismiss);
      node.removeEventListener('click', dismiss);
      node.removeEventListener('keydown', key);
      window.removeEventListener('blur', dismiss);
    },
  };
};

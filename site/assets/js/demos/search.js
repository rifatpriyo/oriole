// The hero window's search: the bar in the title bar opens oriole's palette
// (CommandPalette.svelte), which finds services and runs a few of its actions
// on the drawing. The words under the window type themselves into it.
import { hop } from '../motion.js';
import { showCountdown } from './countdown.js';
import { paletteItems } from './palette-items.js';
import { search } from './palette-search.js';
import { arrive, crossfade, every } from './stage.js';

/** What the drawing can't do. */
const ELSEWHERE = {
  'dnd-dial': 'In oriole, this opens the dial. You can turn one at 14:00, further down.',
  history: 'In oriole, this opens your last 50 notifications.',
  downloads: 'In oriole, this opens the Downloads pane.',
  settings: 'In oriole, this opens Settings.',
  report: 'In oriole, this opens a bug report that you fill in and send yourself.',
  coffee: 'In oriole, this opens the support page in your browser.',
  quit: 'oriole would quit now. The drawing stays.',
};

const icon = (name) => `<svg aria-hidden="true"><use href="assets/icons.svg#${name}"/></svg>`;

export function setUpSearch() {
  const demo = document.querySelector('[data-search-demo]');
  if (!demo) return;
  const app = demo.querySelector('.app-window');
  const bar = app.querySelector('.aw-search');
  const pill = app.querySelector('.aw-count');
  const said = demo.querySelector('[data-said]');
  const bell = app.querySelector('[data-bell] use');
  const behind = [app.querySelector('.aw-rail'), app.querySelector('.aw-panel')];
  const isMac = document.documentElement.classList.contains('is-mac');
  const firstWords = said.textContent;
  /** What was chosen lately leads among equals, so "dark" begins with a theme that shows. */
  let recent = ['theme-paper'];
  let stopClock = null;
  let close = null;

  const hide = (hidden) => {
    for (const part of behind) part.inert = hidden;
  };

  function state() {
    const unread = {};
    for (const badge of app.querySelectorAll('[data-service] > .aw-badge')) unread[badge.parentElement.dataset.service] = badge.textContent;
    return {
      dnd: !!stopClock,
      theme: app.dataset.theme,
      unread,
      current: app.querySelector('[data-service][aria-selected="true"]')?.dataset.service ?? null,
    };
  }

  /** Turns Do not disturb on for some minutes, or off. */
  function dnd(minutes) {
    stopClock?.();
    stopClock = null;
    bell.setAttribute('href', `assets/icons.svg#${minutes ? 'moon' : 'bell'}`);
    if (!minutes) {
      showCountdown(pill);
      return;
    }
    const until = Date.now() + minutes * 60_000;
    const tick = () => {
      const left = (until - Date.now()) / 1000;
      if (left <= 0) dnd(0);
      else showCountdown(pill, left, minutes * 60);
    };
    stopClock = every(app, 1000, tick);
    tick();
    arrive(pill, { duration: 240 });
  }

  function theme(choice) {
    const light = matchMedia('(prefers-color-scheme: light)').matches;
    const next = choice === 'system' ? (light ? 'paper' : 'oriole') : choice;
    if (next === app.dataset.theme) return;
    crossfade(app, () => { app.dataset.theme = next; });
    hop(app.parentElement.querySelector('[data-perch]'));
  }

  function lock() {
    const cover = document.createElement('div');
    cover.className = 'aw-locked';
    cover.innerHTML = '<svg class="aw-mark" aria-hidden="true"><use href="assets/icons.svg#mark"/></svg><p class="t-title">oriole is locked.</p><p class="t-small">In oriole, your PIN opens it again.</p><button type="button">Unlock the drawing</button>';
    app.classList.add('is-locked');
    hide(true);
    app.append(cover);
    arrive(cover, { duration: 200 });
    const button = cover.querySelector('button');
    button.focus({ preventScroll: true });
    button.addEventListener('click', () => {
      cover.remove();
      app.classList.remove('is-locked');
      hide(false);
      bar.focus({ preventScroll: true });
    });
  }

  function run(item) {
    said.textContent = ELSEWHERE[item.id] ?? firstWords;
    recent = [item.id, ...recent];
    if (item.service) {
      const tile = app.querySelector(`.aw-services [data-service="${item.service}"]`);
      tile.click();
      tile.focus({ preventScroll: true });
      hop(tile);
    } else if (item.theme) {
      theme(item.theme);
      // The next "dark" leads with the way back.
      recent = [app.dataset.theme === 'paper' ? 'theme-oriole' : 'theme-paper', ...recent];
    } else if (item.length) dnd(item.length);
    else if (item.id === 'dnd-off') dnd(0);
    else if (item.id === 'lock') lock();
  }

  function open(typed = '', withKeyboard = true) {
    close?.(false);
    app.querySelector('.aw-locked button')?.click();
    const layer = document.createElement('div');
    layer.className = 'aw-palette';
    layer.innerHTML = `<div class="pal-scrim"></div>
      <div class="pal-card" role="dialog" aria-label="Search oriole">
        <div class="pal-field">${icon('search')}<input type="text" role="combobox" autocomplete="off" autocapitalize="off" spellcheck="false" maxlength="40" aria-label="Search oriole" aria-expanded="true" aria-controls="pal-list" aria-autocomplete="list" placeholder="Jump to a service or run an action…"><kbd>Esc</kbd></div>
        <div class="pal-list" id="pal-list" role="listbox" aria-label="Results"></div>
        <p class="pal-foot" aria-hidden="true"><span>↑↓ to move · Enter to open · Esc to close</span></p>
      </div>`;
    const card = layer.querySelector('.pal-card');
    const input = layer.querySelector('input');
    const list = layer.querySelector('.pal-list');
    const items = paletteItems(state(), isMac ? 'Match macOS' : undefined);
    let rows = [];
    let selected = 0;

    function choose(index) {
      selected = index;
      rows.forEach(({ row }, i) => row.setAttribute('aria-selected', String(i === index)));
      const now = rows[index]?.row;
      if (!now) {
        input.removeAttribute('aria-activedescendant');
        return;
      }
      input.setAttribute('aria-activedescendant', now.id);
      // Only the list scrolls, never the page.
      const below = now.offsetTop + now.offsetHeight + 8 - list.clientHeight;
      if (now.offsetTop - 8 < list.scrollTop) list.scrollTop = now.offsetTop - 8;
      else if (below > list.scrollTop) list.scrollTop = below;
    }

    function drawRow({ item, places }) {
      const row = document.createElement('div');
      const picture = item.service ? `<img src="assets/services/${item.service}.svg" alt="">` : icon(item.icon);
      const keys = item.keys?.[isMac ? 1 : 0].split(' ') ?? [];
      row.className = 'pal-row';
      row.id = `pal-${item.id}`;
      row.setAttribute('role', 'option');
      row.innerHTML = `<span class="pal-icon">${picture}</span><span class="pal-label"></span>${item.detail ? `<span class="pal-detail">${item.detail}</span>` : ''}${keys.length ? `<span class="pal-keys">${keys.map((key) => `<kbd>${key}</kbd>`).join('')}</span>` : ''}`;
      const label = row.querySelector('.pal-label');
      [...item.label].forEach((letter, i) => {
        if (!places.includes(i)) {
          label.append(letter);
          return;
        }
        const found = document.createElement('b');
        found.textContent = letter;
        label.append(found);
      });
      label.normalize();
      return row;
    }

    function draw() {
      const found = search(items, input.value, recent);
      const groups = [...new Set(found.map(({ item }) => item.group))];
      // The headings help to tell several kinds of rows apart.
      const headed = !input.value.trim() || groups.length > 1;
      rows = [];
      list.replaceChildren();
      for (const group of groups) {
        if (headed) {
          const heading = document.createElement('p');
          heading.className = 'pal-heading';
          heading.setAttribute('aria-hidden', 'true');
          heading.textContent = group;
          list.append(heading);
        }
        for (const hit of found.filter(({ item }) => item.group === group)) {
          const row = drawRow(hit);
          const index = rows.push({ row, item: hit.item }) - 1;
          row.addEventListener('pointermove', () => index !== selected && choose(index));
          row.addEventListener('click', () => pick(index));
          list.append(row);
        }
      }
      if (!rows.length) {
        list.innerHTML = '<div class="pal-none" role="status"><p class="pal-lead"></p><p>Try a service name, or words like theme, mute or lock.</p></div>';
        list.querySelector('.pal-lead').textContent = `No matches for “${input.value.trim()}”`;
      }
      list.scrollTop = 0;
      choose(0);
    }

    const away = (event) => {
      if (!layer.contains(event.target) || event.target.className === 'pal-scrim') close(false);
    };
    close = (refocus = true) => {
      close = null;
      document.removeEventListener('pointerdown', away, true);
      bar.setAttribute('aria-expanded', 'false');
      hide(false);
      if (refocus) bar.focus({ preventScroll: true });
      layer.remove();
    };
    function pick(index) {
      const chosen = rows[index]?.item;
      if (!chosen) return;
      close();
      run(chosen);
    }

    input.addEventListener('input', draw);
    card.addEventListener('keydown', (event) => {
      const last = rows.length - 1;
      const next = { ArrowDown: selected >= last ? 0 : selected + 1, ArrowUp: selected ? selected - 1 : last }[event.key];
      if (next !== undefined) choose(next);
      else if (event.key === 'Enter') pick(selected);
      else if (event.key === 'Escape') close();
      else return;
      event.preventDefault();
      event.stopPropagation();
    });
    // Tab leaves it for the rest of the page.
    card.addEventListener('focusout', (event) => {
      if (event.relatedTarget && !layer.contains(event.relatedTarget)) close?.(false);
    });

    input.value = typed;
    app.append(layer);
    hide(true);
    bar.setAttribute('aria-expanded', 'true');
    document.addEventListener('pointerdown', away, true);
    draw();
    arrive(card, { y: -6, duration: 200 });
    if (withKeyboard) input.focus({ preventScroll: true });
  }

  bar.addEventListener('click', () => open());
  demo.querySelector('[data-tries]').addEventListener('click', (event) => {
    const word = event.target.closest('button')?.dataset.try;
    if (!word) return;
    app.scrollIntoView({ block: 'nearest' });
    // On a touch screen, focus would bring the keyboard up over the results.
    open(word, matchMedia('(hover: hover)').matches);
  });
}

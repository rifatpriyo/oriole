// What every demo on the page shares: when it may start, time that stands still
// while nobody is looking, and oriole's few small movements.

export const EASE_OUT = 'cubic-bezier(0.23, 1, 0.32, 1)';
export const EASE_IN_OUT = 'cubic-bezier(0.77, 0, 0.175, 1)';

const query = window.matchMedia('(prefers-reduced-motion: reduce)');
/** Whether Windows' animation effects are off. Read when something is about to move. */
export const reduced = () => query.matches;

/**
 * Runs `start` with the element, once it is within 200 px of the screen. The
 * Tab key can get there before the page has finished scrolling, so focus
 * starts it too.
 */
export function whenNear(selector, start) {
  const element = document.querySelector(selector);
  if (!element) return;
  const begin = () => {
    observer.disconnect();
    element.removeEventListener('focusin', begin);
    start(element);
  };
  const observer = new IntersectionObserver((entries) => {
    if (entries.some((entry) => entry.isIntersecting)) begin();
  }, { rootMargin: '200px' });
  observer.observe(element);
  element.addEventListener('focusin', begin);
}

const seen = new WeakMap();
function watch(element) {
  if (!seen.has(element)) {
    const state = { onScreen: false };
    seen.set(element, state);
    new IntersectionObserver((entries) => {
      state.onScreen = entries.at(-1).isIntersecting;
    }).observe(element);
  }
  return seen.get(element);
}

/** setInterval that waits while the element or the tab is out of sight. Returns a stop. */
export function every(element, ms, tick) {
  const state = watch(element);
  const timer = setInterval(() => {
    if (state.onScreen && !document.hidden) tick();
  }, ms);
  return () => clearInterval(timer);
}

/** setTimeout on the same clock. `held` can make it wait longer. Returns a stop. */
export function after(element, ms, run, held = () => false) {
  let left = ms;
  const stop = every(element, 100, () => {
    if (held()) return;
    left -= 100;
    if (left > 0) return;
    stop();
    run();
  });
  return stop;
}

export const pause = (ms) => new Promise((done) => setTimeout(done, ms));

/**
 * How large a drawn piece is on the page beside its real size. The chapters'
 * figures are zoomed (features.css), and boxes are measured as they look while
 * lengths inside the piece are its own.
 */
export const scaleOf = (element) => element.getBoundingClientRect().width / element.offsetWidth || 1;

/** One small movement on something that is already there. Nothing under reduced motion. */
export function play(element, frames, duration, easing = EASE_OUT) {
  if (element && !reduced()) element.animate(frames, { duration, easing });
}

/** Fades something in, from a few pixels away unless motion is reduced. */
export function arrive(element, { x = 0, y = 0, duration = 160, delay = 0 } = {}) {
  const from = { opacity: 0 };
  if (!reduced()) from.transform = `translate(${x}px, ${y}px)`;
  return element.animate([from, {}], { duration, delay, easing: EASE_OUT, fill: 'backwards' });
}

/**
 * Changes the words in a .roll. The old ones leave upwards and the new ones
 * come from below, as oriole's counts do. With `y` at 0 they only crossfade.
 */
export function roll(element, text, { y = 4, duration = 120 } = {}) {
  const old = element.lastElementChild;
  if (old.textContent === text) return;
  if (reduced() && y) {
    old.textContent = text;
    return;
  }
  while (element.children.length > 1) element.firstElementChild.remove();
  const next = old.cloneNode();
  next.textContent = text;
  old.setAttribute('aria-hidden', 'true');
  element.append(next);
  next.animate([{ opacity: 0, transform: `translateY(${y}px)` }, {}], { duration, easing: EASE_OUT });
  const leaving = old.animate([{}, { opacity: 0, transform: `translateY(${-y}px)` }], { duration, easing: EASE_OUT, fill: 'forwards' });
  leaving.onfinish = () => old.remove();
}

/** A row slides out to the right, then the gap closes. */
export async function dismissRow(row) {
  if (row.inert) return;
  row.inert = true;
  const slide = { opacity: 0 };
  if (!reduced()) slide.transform = 'translateX(24px)';
  await row.animate([{}, slide], { duration: 180, easing: EASE_OUT, fill: 'forwards' }).finished;
  if (!reduced()) {
    row.classList.add('is-closing');
    await row.animate([{ height: `${row.offsetHeight}px` }, { height: 0 }], { duration: 200, easing: EASE_IN_OUT }).finished;
  }
  row.remove();
}

/** The old look fades off the new one that `change` makes, as with oriole's themes. */
export function crossfade(element, change, duration = 200) {
  const old = element.cloneNode(true);
  for (const part of [old, ...old.querySelectorAll('[id]')]) part.removeAttribute('id');
  old.setAttribute('aria-hidden', 'true');
  old.inert = true;
  old.classList.add('is-fading');
  element.after(old);
  change();
  const fading = old.animate([{ opacity: 1 }, { opacity: 0 }], { duration, easing: 'ease', fill: 'forwards' });
  fading.onfinish = () => old.remove();
}

/**
 * A set of role="radio" buttons: one Tab stop, and the arrows choose. Calls
 * `choose` with the chosen button's data-value.
 */
export function setUpRadios(group, choose) {
  const options = [...group.querySelectorAll('[role="radio"]')];
  const select = (option) => {
    if (option.getAttribute('aria-checked') === 'true') return;
    for (const other of options) {
      other.setAttribute('aria-checked', String(other === option));
      other.tabIndex = other === option ? 0 : -1;
    }
    choose(option.dataset.value);
  };
  for (const option of options) option.tabIndex = option.getAttribute('aria-checked') === 'true' ? 0 : -1;
  group.addEventListener('click', (event) => {
    const option = event.target.closest('[role="radio"]');
    if (option) select(option);
  });
  group.addEventListener('keydown', (event) => {
    const at = options.indexOf(document.activeElement);
    const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[event.key];
    if (at < 0 || !step) return;
    event.preventDefault();
    const next = options[(at + step + options.length) % options.length];
    next.focus();
    select(next);
  });
  return (value) => select(options.find((option) => option.dataset.value === value));
}

/** Turns a role="switch" button on and off. Calls `changed` with the new state. */
export function setUpSwitch(button, changed) {
  button.addEventListener('click', () => {
    const on = button.getAttribute('aria-checked') !== 'true';
    button.setAttribute('aria-checked', String(on));
    changed?.(on);
  });
}

/**
 * Opens a menu inside a drawn piece, beside the button that asked for it.
 * Entries are { text, note, icon, disabled, run }, null for a line, or a plain
 * string for words that can't be chosen. `look` is a class for the menu.
 */
export function openMenu(button, piece, entries, { look = '', side = false } = {}) {
  const menu = document.createElement('div');
  menu.className = `menu ${look}`;
  menu.setAttribute('role', 'menu');
  menu.setAttribute('aria-label', button.getAttribute('aria-label'));
  for (const entry of entries) {
    const item = document.createElement(entry?.run ? 'button' : 'div');
    if (!entry) item.className = 'menu-line';
    else {
      item.className = 'menu-item';
      const words = document.createElement('span');
      words.textContent = entry.text ?? entry;
      if (entry.icon) item.innerHTML = `<svg aria-hidden="true"><use href="assets/icons.svg#${entry.icon}"/></svg>`;
      item.append(words);
      if (entry.note) {
        const note = document.createElement('small');
        note.textContent = entry.note;
        words.append(note);
      }
    }
    item.setAttribute('role', entry ? 'menuitem' : 'separator');
    if (entry?.run) {
      item.type = 'button';
      item.tabIndex = -1;
      item.disabled = !!entry.disabled;
      item.addEventListener('click', () => {
        close(true);
        entry.run();
      });
    } else if (entry) item.setAttribute('aria-disabled', 'true');
    menu.append(item);
  }
  piece.append(menu);

  // Beside the button or under it, and always inside the piece.
  const box = piece.getBoundingClientRect();
  const at = button.getBoundingClientRect();
  const scale = scaleOf(piece);
  const right = (at.right - box.left) / scale;
  const bottom = (at.bottom - box.top) / scale;
  const room = (value, size, whole) => Math.max(4, Math.min(value, whole - size - 4));
  const left = side ? right + 6 : right - menu.offsetWidth;
  let top = side ? bottom - menu.offsetHeight : bottom + 4;
  if (!side && top + menu.offsetHeight > piece.offsetHeight - 4) top = (at.top - box.top) / scale - menu.offsetHeight - 4;
  menu.style.setProperty('--x', `${room(left, menu.offsetWidth, piece.offsetWidth)}px`);
  menu.style.setProperty('--y', `${room(top, menu.offsetHeight, piece.offsetHeight)}px`);
  menu.classList.add('is-open');
  button.setAttribute('aria-expanded', 'true');

  const items = [...menu.querySelectorAll('button:not(:disabled)')];
  items[0]?.focus({ preventScroll: true });

  const away = (event) => {
    if (!menu.contains(event.target) && !button.contains(event.target)) close(false);
  };
  function close(refocus) {
    menu.remove();
    button.setAttribute('aria-expanded', 'false');
    document.removeEventListener('pointerdown', away, true);
    if (refocus) button.focus({ preventScroll: true });
  }
  document.addEventListener('pointerdown', away, true);
  menu.addEventListener('focusout', (event) => {
    if (event.relatedTarget && !menu.contains(event.relatedTarget) && event.relatedTarget !== button) close(false);
  });
  menu.addEventListener('keydown', (event) => {
    const index = items.indexOf(document.activeElement);
    const next = { ArrowDown: index + 1, ArrowUp: index - 1, Home: 0, End: items.length - 1 }[event.key];
    if (event.key === 'Escape' || event.key === 'Tab') {
      event.preventDefault();
      event.stopPropagation();
      close(true);
    } else if (next !== undefined) {
      event.preventDefault();
      event.stopPropagation();
      items[(next + items.length) % items.length].focus();
    }
  });
  return close;
}

/** Runs `open` on a right click, a long press, the menu key or Shift+F10. */
export function onContextMenu(element, open) {
  element.addEventListener('contextmenu', (event) => {
    event.preventDefault();
    // Windows sends this after the key below, too.
    if (!element.closest('.app-piece').querySelector('.menu')) open(event.target);
  });
  element.addEventListener('keydown', (event) => {
    if (event.key !== 'ContextMenu' && !(event.key === 'F10' && event.shiftKey)) return;
    event.preventDefault();
    open(event.target);
  });
}

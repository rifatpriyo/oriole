// Makes a drawn oriole window work: switching services, the first-open colour
// fill, badges and the keyboard. Every [data-app-window] on the page gets its
// own state, so there can be more than one. data-theme and data-rail are plain
// attributes that app-mock.css reads.
import { createPage } from './mock-pages.js';
import { hop, playFill } from './motion.js';

let windows = 0;

export function setUpAppWindows() {
  for (const root of document.querySelectorAll('[data-app-window]')) setUpAppWindow(root);
}

function setUpAppWindow(root) {
  const id = `app-window-${++windows}`;
  const frame = root.parentElement;
  const rail = root.querySelector('.aw-services');
  const panel = root.querySelector('.aw-panel');
  const pane = root.querySelector('.aw-pane');
  const divider = root.querySelector('.aw-divider');
  const bird = frame.querySelector('[data-perch]');
  const tabs = [...rail.querySelectorAll('[data-service]')];
  /** Service id to its page. Pages stay loaded, as they do in oriole. */
  const pages = new Map();
  let current = null;
  let stopOpening = null;
  /** A window can begin with a service open. Its page is in the HTML then. */
  const opened = tabs.find((tab) => tab.getAttribute('aria-selected') === 'true');

  const isHorizontal = () => /top|bottom/.test(root.dataset.rail);

  rail.setAttribute('role', 'tablist');
  rail.setAttribute('aria-label', 'Services');
  const orient = () => rail.setAttribute('aria-orientation', isHorizontal() ? 'horizontal' : 'vertical');
  orient();
  new MutationObserver(orient).observe(root, { attributeFilter: ['data-rail'] });
  panel.id = `${id}-panel`;
  panel.setAttribute('role', 'tabpanel');
  panel.setAttribute('aria-label', 'Start screen');
  tabs.forEach((tab, i) => {
    tab.id = `${id}-${tab.dataset.service}`;
    tab.setAttribute('role', 'tab');
    tab.setAttribute('aria-selected', 'false');
    tab.setAttribute('aria-controls', panel.id);
    tab.tabIndex = i === 0 ? 0 : -1;
  });

  function select(tab) {
    if (tab === current) return;
    stopOpening?.();
    stopOpening = null;
    current = tab;
    for (const other of tabs) {
      other.setAttribute('aria-selected', String(other === tab));
      other.tabIndex = other === tab ? 0 : -1;
    }
    pane.textContent = tab.dataset.name;
    pane.hidden = divider.hidden = false;
    panel.removeAttribute('aria-label');
    panel.setAttribute('aria-labelledby', tab.id);
    panel.tabIndex = 0;
    if (pages.has(tab.dataset.service)) show(tab);
    else open(tab);
  }

  /** The first visit: the icon fills on the rail and beside "Opening…". */
  function open(tab) {
    const icon = tab.querySelector('.fill-icon');
    const line = document.createElement('div');
    const text = document.createElement('p');
    line.className = 'aw-opening';
    line.setAttribute('role', 'status');
    text.textContent = `Opening ${tab.dataset.name}…`;
    line.append(icon.cloneNode(true), text);
    panel.replaceChildren(line);
    tab.setAttribute('aria-busy', 'true');

    playFill(line.firstChild);
    const stopFill = playFill(icon, () => {
      stopOpening();
      stopOpening = null;
      const page = createPage(tab.dataset.service, tab.dataset.name);
      page.classList.add('is-new');
      page.addEventListener('animationend', () => page.classList.remove('is-new'), { once: true });
      pages.set(tab.dataset.service, page);
      show(tab);
    });
    stopOpening = () => {
      stopFill();
      tab.removeAttribute('aria-busy');
    };
    hop(bird);
  }

  function show(tab) {
    panel.replaceChildren(pages.get(tab.dataset.service));
    tab.querySelector('.aw-badge')?.remove();
    tab.setAttribute('aria-label', tab.dataset.name);
  }

  if (opened) {
    pages.set(opened.dataset.service, panel.querySelector('.aw-page'));
    select(opened);
  }

  rail.addEventListener('click', (event) => {
    const tab = event.target.closest('[data-service]');
    if (tab) select(tab);
  });

  // The arrows move between services. Enter and Space select, as on any button.
  rail.addEventListener('keydown', (event) => {
    const at = tabs.indexOf(document.activeElement);
    const last = tabs.length - 1;
    const next = {
      [isHorizontal() ? 'ArrowRight' : 'ArrowDown']: at === last ? 0 : at + 1,
      [isHorizontal() ? 'ArrowLeft' : 'ArrowUp']: at === 0 ? last : at - 1,
      Home: 0,
      End: last,
    }[event.key];
    if (at < 0 || next === undefined) return;
    event.preventDefault();
    tabs[next].focus();
  });

  panel.addEventListener('click', (event) => {
    const tile = event.target.closest('[data-open]');
    if (!tile) return;
    const tab = tabs.find((candidate) => candidate.dataset.service === tile.dataset.open);
    // The tile is about to go, so focus moves to the same service's tab.
    tab.focus({ preventScroll: true });
    select(tab);
  });

  // The bird on the window's edge hops once the window has settled.
  Promise.all(frame.getAnimations().map((animation) => animation.finished)).then(() => hop(bird), () => {});
}

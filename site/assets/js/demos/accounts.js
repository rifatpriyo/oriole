// 09:15. More than one account of a service: each has its own tile, number,
// badge and page. A tile's menu adds one, up to four, as in account_menu.rs.
// What is typed in one account stays there, because its page stays loaded.
import { hop } from '../motion.js';
import { arrive, onContextMenu, openMenu, whenNear } from './stage.js';

const MOST = 4;
const PAGES = {
  'whatsapp-1': { name: 'WhatsApp', who: 'Your own number', rows: [['Lina', 'Are you coming to the library?'], ['Tom', 'Photo'], ['Family', 'Dinner at eight']] },
  'whatsapp-2': { name: 'Shop phone', who: "The shop's number", rows: [['Mrs Haque', 'Is the blue one back in stock?'], ['Kofi', 'I can take Saturday']] },
  'gmail-1': { name: 'Gmail', who: 'ayesha.k@example.com', rows: [['Tom', 'Garden photos'], ['Lina', 'Train times for Saturday'], ['City library', 'Your book is ready']] },
  'gmail-2': { name: 'School mail', who: 'ayesha@school.example', rows: [['Physics', 'Lab report 3 due Friday 23:59'], ['Design history', 'Room change on Tuesday'], ['Sofia', 'Slides for Monday']] },
  'outlook-1': { name: 'Outlook', who: 'Work or school account', rows: [['Priya', "Friday's rota"], ['Mateo', 'Notes from this morning']] },
};

export function setUpAccounts() {
  whenNear('[data-demo="accounts"]', (demo) => {
    const piece = demo.querySelector('.app-piece');
    const rail = demo.querySelector('.aw-services');
    const page = demo.querySelector('.account-page');
    const title = page.querySelector('[data-name]');
    const icon = page.querySelector('img');
    const draft = page.querySelector('input');
    const note = page.querySelector('[data-note]');
    const drafts = new Map();
    const pages = new Map(Object.entries(PAGES));
    let current = rail.querySelector('[aria-selected="true"]');
    let made = 0;

    const all = () => [...rail.querySelectorAll('[role="tab"]')];
    const of = (service) => all().filter((tile) => tile.dataset.service === service);

    function label(tile) {
      const unread = tile.querySelector('.aw-badge')?.textContent;
      tile.setAttribute('aria-label', `${pages.get(tile.dataset.account).name}${unread ? `, ${unread} unread` : ''}`);
    }

    function open(tile, said = '') {
      drafts.set(current.dataset.account, draft.value);
      current = tile;
      for (const other of all()) {
        other.setAttribute('aria-selected', String(other === tile));
        other.tabIndex = other === tile ? 0 : -1;
      }
      const { name, who, rows } = pages.get(tile.dataset.account);
      page.setAttribute('aria-labelledby', tile.id);
      title.textContent = name;
      icon.src = `assets/services/${tile.dataset.service}.svg`;
      page.querySelector('[data-who]').textContent = who;
      page.querySelector('[data-rows]').replaceChildren(...rows.map(([from, about]) => {
        const row = document.createElement('p');
        const sender = document.createElement('b');
        const subject = document.createElement('span');
        row.className = 'profile-item';
        sender.textContent = from;
        subject.textContent = about;
        row.append(sender, subject);
        return row;
      }));
      draft.hidden = !rows.length;
      draft.value = drafts.get(tile.dataset.account) ?? '';
      draft.setAttribute('aria-label', `Reply in ${name}`);
      note.textContent = said || (draft.value.trim() ? 'Still here, just as you left it.' : '');
      arrive(page.firstElementChild);
    }

    /** One account has no number. From the second on, each tile has its place. */
    function number(service) {
      const tiles = of(service);
      tiles.forEach((tile, i) => {
        const chip = tile.querySelector('.aw-chip');
        chip.textContent = i + 1;
        chip.hidden = tiles.length < 2;
      });
    }

    function add(tile) {
      const { service, brand } = tile.dataset;
      const next = tile.cloneNode(true);
      const id = `${service}-new-${++made}`;
      next.id = `account-${id}`;
      next.dataset.account = id;
      next.querySelector('.aw-badge')?.remove();
      of(service).at(-1).after(next);
      pages.set(id, { name: `${brand} ${of(service).length}`, who: 'Signed out', rows: [] });
      number(service);
      label(next);
      open(next, `A new account starts signed out. You sign in on ${brand}'s own page.`);
      next.focus({ preventScroll: true });
      // Only the rail scrolls, never the page.
      rail.scrollTop = next.offsetTop - rail.offsetTop - rail.clientHeight / 2;
      hop(next.querySelector('.fill-icon'));
    }

    function remove(tile) {
      const tiles = of(tile.dataset.service);
      const nearest = tiles[tiles.indexOf(tile) - 1];
      open(nearest);
      tile.remove();
      number(tile.dataset.service);
      note.textContent = 'Removed. oriole asks first, then signs that account out and deletes its data.';
      nearest.focus({ preventScroll: true });
    }

    function rename(tile) {
      open(tile);
      const field = document.createElement('input');
      const account = pages.get(tile.dataset.account);
      field.className = 'account-rename';
      field.maxLength = 24;
      field.value = account.name;
      field.setAttribute('aria-label', 'Account name');
      title.replaceChildren(field);
      field.focus({ preventScroll: true });
      field.select();
      let done = false;
      const finish = (keep) => {
        if (done) return;
        done = true;
        if (keep && field.value.trim()) account.name = field.value.trim();
        label(tile);
        if (current === tile) title.textContent = account.name;
      };
      field.addEventListener('blur', () => finish(true));
      field.addEventListener('keydown', (event) => {
        if (event.key !== 'Enter' && event.key !== 'Escape') return;
        event.preventDefault();
        finish(event.key === 'Enter');
        tile.focus({ preventScroll: true });
      });
    }

    function menu(tile) {
      const tiles = of(tile.dataset.service);
      const full = tiles.length >= MOST;
      openMenu(tile, piece, [
        {
          text: `Add another ${tile.dataset.brand} account${full ? ` (${MOST} is the most)` : ''}`,
          disabled: full,
          run: () => add(tile),
        },
        ...(tiles.length > 1 ? [null, { text: 'Rename…', run: () => rename(tile) }] : []),
        ...(tiles.indexOf(tile) > 0 ? [null, { text: 'Remove this account…', run: () => remove(tile) }] : []),
      ], { look: 'menu--windows', side: true });
    }

    rail.addEventListener('click', (event) => {
      const tile = event.target.closest('[role="tab"]');
      if (tile && tile !== current) open(tile);
    });
    rail.addEventListener('keydown', (event) => {
      const tiles = all();
      const at = tiles.indexOf(document.activeElement);
      const next = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: tiles.length - 1 }[event.key];
      if (at < 0 || next === undefined) return;
      event.preventDefault();
      tiles[(next + tiles.length) % tiles.length].focus();
    });
    onContextMenu(rail, (target) => {
      const tile = target.closest('[role="tab"]');
      if (tile) menu(tile);
    });
    // For touch screens that have no right click.
    demo.querySelector('[data-menu]').addEventListener('click', () => menu(current));
  });
}

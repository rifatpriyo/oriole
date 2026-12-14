// 12:10. The Downloads pane. One file finishes saving while you watch, rows can
// be taken off the list, and a program only ever opens in its folder.
import { after, arrive, dismissRow, openMenu, reduced, whenNear } from './stage.js';

const SAVING = 3000;
const TOAST = 8000;

export function setUpDownloads() {
  whenNear('[data-demo="downloads"]', (demo) => {
    const piece = demo.querySelector('.app-piece');
    const pane = demo.querySelector('.downloads-pane');
    const toast = demo.querySelector('[data-toast]');
    const count = demo.querySelector('[data-count]');
    const clear = demo.querySelector('[data-clear]');
    const empty = demo.querySelector('[data-empty]');
    const again = demo.querySelector('[data-again]');
    const days = [...demo.querySelectorAll('[data-day]')];
    const rows = [...demo.querySelectorAll('[data-item]')];
    const lists = rows.map((row) => row.parentElement);

    function tally() {
      const left = demo.querySelectorAll('[data-item]').length;
      count.textContent = left ? `${left} ${left === 1 ? 'file' : 'files'}` : '';
      for (const day of days) day.hidden = !day.querySelector('[data-item]');
      clear.disabled = !demo.querySelector('[data-item]:not([data-saving])');
      empty.hidden = left > 0;
      again.hidden = left === rows.length;
    }

    async function remove(row) {
      const others = [...demo.querySelectorAll('[data-item]')];
      const at = others.indexOf(row);
      const next = others[at + 1] ?? others[at - 1];
      (next?.querySelector('[data-more]') ?? pane).focus({ preventScroll: true });
      await dismissRow(row);
      tally();
    }

    function finish({ quietly = false } = {}) {
      const row = demo.querySelector('[data-saving]');
      delete row.dataset.saving;
      const status = row.querySelector('[data-status]');
      status.innerHTML = '<svg class="file-done" aria-hidden="true"><use href="assets/icons.svg#circle-check"/></svg>Just now';
      row.querySelector('.ap-button--main').disabled = false;
      tally();
      if (quietly) return;
      // The toast takes its height from the list, which stays at its end if it was there.
      const atEnd = pane.scrollTop > 0 && pane.scrollTop + pane.clientHeight >= pane.scrollHeight - 1;
      toast.hidden = false;
      if (atEnd) pane.scrollTop = pane.scrollHeight;
      arrive(toast, { y: -4 });
      after(demo, TOAST, hideToast, () => toast.matches(':hover, :focus-within'));
    }

    function hideToast() {
      if (toast.contains(document.activeElement)) pane.focus({ preventScroll: true });
      toast.hidden = true;
    }

    // Nothing plays by itself under reduced motion, so the file is simply there.
    if (reduced()) finish({ quietly: true });
    else after(pane, SAVING, finish);

    toast.querySelector('[data-dismiss]').addEventListener('click', hideToast);
    demo.querySelector('[data-folder]').addEventListener('click', (event) => {
      const note = event.target.closest('li').querySelector('[data-note]');
      if (note.textContent) return;
      note.textContent = "Programs never run from oriole. It's shown in its folder instead.";
      arrive(note, { y: -4 });
      pane.scrollTop = pane.scrollHeight;
    });
    for (const row of rows) {
      const more = row.querySelector('[data-more]');
      more.addEventListener('click', () => {
        if (more.getAttribute('aria-expanded') === 'true') return;
        const saving = 'saving' in row.dataset;
        const folder = { text: 'Show in folder', icon: 'folder-open', disabled: saving, run: () => {} };
        openMenu(more, piece, [
          ...('program' in row.dataset ? [] : [folder]),
          { text: 'Remove from list', note: 'The file stays on disk', icon: 'trash-2', disabled: saving, run: () => remove(row) },
        ], { look: 'menu--oriole' });
      });
    }
    clear.addEventListener('click', () => {
      for (const row of demo.querySelectorAll('[data-item]:not([data-saving])')) row.remove();
      tally();
      pane.focus({ preventScroll: true });
    });
    again.addEventListener('click', () => {
      rows.forEach((row, at) => {
        for (const animation of row.getAnimations()) animation.cancel();
        row.inert = false;
        row.classList.remove('is-closing');
        lists[at].append(row);
      });
      tally();
      pane.focus({ preventScroll: true });
    });
  });
}

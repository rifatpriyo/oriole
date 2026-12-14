// 16:30. The notification history: filters, dismissing, Clear all and the keys,
// with the movements of HistoryPanel.svelte.
import { arrive, dismissRow, EASE_IN_OUT, EASE_OUT, pause, play, reduced, roll, scaleOf, whenNear } from './stage.js';

const LEAVE = 180;
const LEAVE_STEP = 20;

export function setUpHistory() {
  whenNear('[data-demo="history"]', (demo) => {
    const piece = demo.querySelector('.app-piece');
    const button = demo.querySelector('[data-history]');
    const badge = button.querySelector('.history-badge');
    const panel = demo.querySelector('.history-panel');
    const count = panel.querySelector('[data-count]');
    const calm = panel.querySelector('[data-calm]');
    const asking = panel.querySelector('[data-asking]');
    const pills = panel.querySelector('.history-pills');
    const list = panel.querySelector('ul');
    const empty = panel.querySelector('[data-empty]');
    const day = panel.querySelector('.history-day');
    const closeButton = panel.querySelector('[data-close]');
    const page = demo.querySelector('.history-page');
    const replay = demo.querySelector('[data-again]');
    const all = [...list.querySelectorAll('[data-from]')];
    const mark = pills.querySelector('.history-mark');
    let filter = '';
    let current = all[0];

    const rows = () => [...list.querySelectorAll('[data-from]')].filter((row) => !row.inert);
    const shown = () => rows().filter((row) => !row.hidden);
    const opener = (row) => row.querySelector('.history-open');

    function setCurrent(row) {
      current = row;
      for (const other of all) {
        for (const part of other.querySelectorAll('button')) part.tabIndex = other === row ? 0 : -1;
      }
    }
    function focusRow(row) {
      setCurrent(row);
      opener(row).focus({ preventScroll: true });
      const at = row.offsetTop - list.parentElement.offsetTop;
      const box = list.parentElement;
      if (at < box.scrollTop) box.scrollTop = at;
      else if (at + row.offsetHeight > box.scrollTop + box.clientHeight) box.scrollTop = at + row.offsetHeight - box.clientHeight;
    }

    /** What the header, the pills and the empty state say about the rows. */
    function tell() {
      const left = rows();
      roll(count, left.length ? String(left.length) : '');
      calm.querySelector('[data-clear]').hidden = !left.length;
      const sources = new Set(left.map((row) => row.dataset.from));
      for (const pill of pills.children) pill.hidden = pill.dataset.from !== '' && !sources.has(pill.dataset.from);
      pills.hidden = sources.size < 2;
      day.hidden = !left.length;
      replay.hidden = left.length === all.length;
      // A filter whose last entry has gone goes back to All.
      if (filter && !sources.has(filter)) choose('');
      if (!shown().includes(current) && shown().length) setCurrent(shown()[0]);
    }

    function choose(from) {
      if (from === filter) return;
      filter = from;
      const before = mark.getBoundingClientRect();
      for (const pill of pills.children) {
        const on = pill.dataset.from === from;
        pill.setAttribute('aria-pressed', String(on));
        if (on) pill.prepend(mark);
      }
      const to = mark.getBoundingClientRect();
      // The tint slides from the old pill to the new one.
      if (before.width && to.width) {
        play(mark, [
          { transform: `translateX(${(before.left - to.left) / scaleOf(piece)}px) scaleX(${before.width / to.width})`, transformOrigin: '0 50%' },
          { transform: 'none', transformOrigin: '0 50%' },
        ], 220, EASE_IN_OUT);
      }
      for (const row of all) row.hidden = from !== '' && row.dataset.from !== from;
      arrive(list, { duration: 120 });
      if (shown().length) setCurrent(shown()[0]);
    }

    async function dismiss(row) {
      const around = shown();
      const at = around.indexOf(row);
      const next = around[at + 1] ?? around[at - 1];
      const leaving = dismissRow(row);
      if (next) focusRow(next);
      else closeButton.focus({ preventScroll: true });
      tell();
      await leaving;
      if (!rows().length) showEmpty();
    }

    function showEmpty() {
      empty.hidden = false;
      arrive(empty);
    }

    async function clear() {
      ask(false);
      const leaving = shown();
      for (const row of rows()) row.inert = true;
      const last = leaving.length - 1;
      leaving.forEach((row, at) => {
        const frames = [{}, reduced() ? { opacity: 0 } : { opacity: 0, transform: 'translateX(24px)' }];
        row.animate(frames, { duration: LEAVE, delay: reduced() ? 0 : (last - at) * LEAVE_STEP, easing: EASE_OUT, fill: 'both' });
      });
      tell();
      await pause(LEAVE + last * LEAVE_STEP);
      for (const row of all) if (row.inert) row.remove();
      showEmpty();
    }

    function ask(on) {
      asking.querySelector('[data-total]').textContent = `Clear all ${rows().length}?`;
      calm.hidden = on;
      asking.hidden = !on;
      (on ? asking.querySelector('[data-cancel]') : closeButton).focus({ preventScroll: true });
    }

    function show() {
      panel.hidden = false;
      badge.hidden = true;
      button.setAttribute('aria-expanded', 'true');
      button.setAttribute('aria-label', 'Notification history');
      arrive(panel.querySelector('header'), { x: 6 });
      arrive(pills, { x: 6 });
      shown().forEach((row, at) => arrive(row, { x: 12, duration: 200, delay: reduced() ? 0 : at * 28 }));
      play(button.querySelector('svg'), [{ transform: 'none' }, { transform: 'rotate(-20deg)', offset: 0.45 }, { transform: 'none' }], 300);
      if (shown().length) focusRow(shown()[0]);
      else closeButton.focus({ preventScroll: true });
    }

    function hide() {
      if (!asking.hidden) ask(false);
      panel.hidden = true;
      button.setAttribute('aria-expanded', 'false');
      button.focus({ preventScroll: true });
    }

    /** Opens the service a notification came from. */
    async function open(row) {
      row.classList.add('is-chosen');
      await pause(120);
      row.classList.remove('is-chosen');
      row.querySelector('.history-dot')?.setAttribute('hidden', '');
      page.querySelector('img').src = row.querySelector('img').src;
      page.querySelector('[data-name]').textContent = row.dataset.name;
      arrive(page, { duration: 120 });
      // In a narrow window the panel covers the page, so it makes way.
      if (panel.offsetWidth === piece.clientWidth) hide();
    }

    list.addEventListener('click', (event) => {
      const row = event.target.closest('[data-from]');
      if (!row) return;
      if (event.target.closest('.history-dismiss')) dismiss(row);
      else if (event.target.closest('.history-open')) open(row);
    });
    list.addEventListener('focusin', (event) => {
      const row = event.target.closest('[data-from]');
      if (row) setCurrent(row);
    });
    pills.addEventListener('click', (event) => {
      const pill = event.target.closest('[data-from]');
      if (pill) choose(pill.dataset.from);
    });
    panel.addEventListener('keydown', (event) => {
      if (event.ctrlKey || event.altKey || event.metaKey) return;
      if (event.key === 'Escape') {
        event.preventDefault();
        if (asking.hidden) hide();
        else ask(false);
        return;
      }
      if (!list.contains(event.target)) return;
      const around = shown();
      const at = around.indexOf(current);
      const to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: around.length - 1 }[event.key];
      if (to !== undefined) focusRow(around[Math.min(around.length - 1, Math.max(0, to))]);
      else if (event.key === 'Delete') {
        if (!event.repeat) dismiss(current);
      } else return;
      event.preventDefault();
    });
    button.addEventListener('click', () => (panel.hidden ? show() : hide()));
    closeButton.addEventListener('click', hide);
    calm.querySelector('[data-clear]').addEventListener('click', () => ask(true));
    asking.querySelector('[data-cancel]').addEventListener('click', () => ask(false));
    asking.querySelector('[data-yes]').addEventListener('click', clear);

    replay.addEventListener('click', () => {
      for (const row of all) {
        for (const animation of row.getAnimations()) animation.cancel();
        row.inert = false;
        row.hidden = false;
        row.classList.remove('is-closing');
        row.querySelector('.history-dot')?.removeAttribute('hidden');
        list.append(row);
      }
      empty.hidden = true;
      choose('');
      setCurrent(all[0]);
      tell();
      if (panel.hidden) {
        // The panel isn't there to show them, so the button counts them.
        badge.hidden = false;
        button.setAttribute('aria-label', `Notification history, ${all.length} new`);
        play(badge, [{ opacity: 0, transform: 'scale(0.6)' }, { opacity: 1, transform: 'scale(1.1)', offset: 0.6 }, { transform: 'none' }], 260);
        button.focus({ preventScroll: true });
      } else {
        all.forEach((row, at) => arrive(row, { x: 12, duration: 200, delay: reduced() ? 0 : at * 28 }));
        focusRow(all[0]);
      }
    });

    setCurrent(all[0]);
  });
}

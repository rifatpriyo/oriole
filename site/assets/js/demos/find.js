// 10:40. oriole's find bar over a chat. The bar takes its height from the page,
// and the search is real. The marks imitate the browser engine's own.
import { countText, findMatches, step } from './find-match.js';
import { arrive, play, roll, scaleOf, whenNear } from './stage.js';

export function setUpFind() {
  whenNear('[data-demo="find"]', (demo) => {
    const bar = demo.querySelector('[role="search"]');
    const field = bar.querySelector('.find-field');
    const input = bar.querySelector('input');
    const placeholder = bar.querySelector('.find-placeholder');
    const count = bar.querySelector('.find-count');
    const spoken = demo.querySelector('[data-spoken]');
    const options = bar.querySelector('.find-options');
    const fold = bar.querySelector('[data-fold]');
    const [previous, next] = bar.querySelectorAll('[data-step]');
    const page = demo.querySelector('.find-page');
    const again = demo.querySelector('[data-again]');
    const lines = [...page.querySelectorAll('[data-line]')];
    const texts = lines.map((line) => line.textContent);
    const on = { matchCase: false, wholeWord: false };
    let matches = findMatches(texts, input.value, on);
    let active = 2;
    let speaking;

    function draw() {
      const shown = input.value && !bar.hidden ? matches : [];
      lines.forEach((line, index) => {
        const parts = [];
        let from = 0;
        shown.forEach((match, at) => {
          if (match.text !== index) return;
          const mark = document.createElement('mark');
          mark.textContent = texts[index].slice(match.start, match.end);
          if (at === active - 1) mark.className = 'is-current';
          parts.push(texts[index].slice(from, match.start), mark);
          from = match.end;
        });
        line.replaceChildren(...parts, texts[index].slice(from));
      });
      const current = page.querySelector('.is-current');
      if (!current) return;
      // Only the chat scrolls to it, never the website.
      const at = current.getBoundingClientRect();
      const box = page.getBoundingClientRect();
      if (at.top < box.top + 40 || at.bottom > box.bottom - 40) page.scrollTop += (at.top - box.top - box.height / 2) / scaleOf(page);
    }

    function tell() {
      const text = input.value ? countText(matches.length, active) : '';
      roll(count, text);
      count.classList.toggle('is-none', input.value !== '' && !matches.length);
      placeholder.hidden = input.value !== '';
      previous.disabled = next.disabled = !matches.length;
      // Once the typing has settled, so it doesn't chatter.
      clearTimeout(speaking);
      speaking = setTimeout(() => (spoken.textContent = matches.length ? `Match ${active} of ${matches.length}` : text), 600);
    }

    function search() {
      const had = matches.length > 0;
      matches = findMatches(texts, input.value, on);
      active = matches.length ? 1 : 0;
      tell();
      draw();
      // Nothing found any more: one soft nudge, not one for every key.
      if (had && !matches.length && input.value) {
        play(field, [0, -4, 3, -2, 0].map((x) => ({ transform: `translateX(${x}px)` })), 260);
      }
    }

    function go(forward) {
      if (!matches.length) return;
      active = step(active, matches.length, forward);
      tell();
      draw();
      play((forward ? next : previous).firstElementChild,
        [{ transform: 'none' }, { transform: `translateY(${forward ? 2 : -2}px)` }, { transform: 'none' }], 140);
      field.querySelector('.find-flash').animate([{ opacity: 0.4 }, { opacity: 0 }], 200);
    }

    function open() {
      const was = bar.hidden;
      bar.hidden = false;
      again.hidden = true;
      if (was) {
        draw();
        // Its parts settle from 6 px above, one after another.
        [...bar.children].forEach((part, at) => arrive(part, { y: -6, delay: at * 24 }));
      }
      input.focus({ preventScroll: true });
      input.select();
    }

    function close() {
      bar.hidden = true;
      again.hidden = false;
      draw();
      again.focus({ preventScroll: true });
    }

    input.addEventListener('input', search);
    for (const button of options.querySelectorAll('button')) {
      button.addEventListener('click', () => {
        const name = button.dataset.option;
        on[name] = !on[name];
        button.setAttribute('aria-pressed', String(on[name]));
        fold.classList.toggle('is-on', on.matchCase || on.wholeWord);
        search();
      });
    }
    fold.addEventListener('click', () => {
      const shown = options.classList.toggle('is-expanded');
      fold.setAttribute('aria-expanded', String(shown));
    });
    previous.addEventListener('click', () => go(false));
    next.addEventListener('click', () => go(true));
    bar.querySelector('[data-close]').addEventListener('click', close);
    again.addEventListener('click', open);

    // The app's keys, but only while the keyboard is inside this figure.
    demo.addEventListener('keydown', (event) => {
      if (event.altKey || event.metaKey) return;
      const { key } = event;
      if (event.ctrlKey) {
        if (key.toLowerCase() !== 'f' || event.shiftKey) return;
        open();
      } else if (bar.hidden) return;
      else if (key === 'F3' || (key === 'Enter' && event.target === input)) go(!event.shiftKey);
      else if (key === 'Escape') close();
      else return;
      event.preventDefault();
    });
  });
}

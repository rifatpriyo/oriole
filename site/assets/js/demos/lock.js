// 17:45. The lock screen: the keypad, the dots, a wrong PIN, the wait after too
// many of them, and the way out. The chat behind it is hidden, not covered.
import { every, pause, reduced, whenNear } from './stage.js';

const PIN = '2580';
/** oriole allows five before the first wait. Three is enough to see it here. */
const TRIES = 3;
const WAIT = 5;

// Each matches an animation in demos.css.
const FILL = 220;
const SHAKE = 420;
const DRAIN_STEP = 40;
const MERGE_AND_RIPPLE = 760;
const CLEAR = 320;
const QUIET_CLEAR = 200;

export function setUpLock() {
  whenNear('[data-demo="lock"]', (demo) => {
    const piece = demo.querySelector('.app-piece');
    const lock = demo.querySelector('.lock');
    const chat = demo.querySelector('.lock-chat');
    const dots = demo.querySelector('.lock-dots');
    const keys = [...demo.querySelectorAll('[data-key]')];
    const arc = demo.querySelector('.lock-arc');
    const help = demo.querySelector('[data-help]');
    const spoken = demo.querySelector('[data-announce]');
    const hint = demo.querySelector('[data-hint]');
    const again = demo.querySelector('[data-again]');
    const firstHint = hint.textContent;
    let pin = '';
    let left = TRIES;
    /** While the dots or the lock itself are busy, keys do nothing. */
    let busy = false;

    function set(value) {
      pin = value;
      [...dots.children].forEach((dot, i) => dot.classList.toggle('is-filled', i < pin.length));
      dots.setAttribute('aria-label', `${pin.length} of 4 digits entered`);
    }

    function say(text, problem) {
      help.textContent = text;
      help.classList.toggle('is-problem', problem);
      spoken.textContent = text;
    }

    function flash(name) {
      const key = keys.find((candidate) => candidate.dataset.key === name);
      key.querySelector('.lock-wash')?.remove();
      const wash = document.createElement('span');
      wash.className = 'lock-wash';
      wash.addEventListener('animationend', () => wash.remove());
      key.append(wash);
    }

    function press(name) {
      if (busy || (name === 'erase' && !pin)) return;
      flash(name);
      if (name === 'erase') return set(pin.slice(0, -1));
      set(pin + name);
      if (pin.length === PIN.length) submit();
    }

    async function submit() {
      busy = true;
      // The last dot fills before anything else happens to it.
      await pause(FILL);
      if (pin === PIN) return unlock();
      left -= 1;
      if (left) say(`Wrong PIN. ${left} ${left === 1 ? 'try' : 'tries'} left before a short wait.`, true);
      else wait();
      dots.dataset.effect = 'error';
      await pause(SHAKE);
      while (pin) {
        set(pin.slice(0, -1));
        await pause(DRAIN_STEP);
      }
      delete dots.dataset.effect;
      if (left) busy = false;
    }

    function wait() {
      let seconds = WAIT;
      // The keys are about to stop working, so focus stays on the lock screen.
      if (keys.includes(document.activeElement)) lock.focus({ preventScroll: true });
      for (const key of keys) key.disabled = true;
      lock.classList.add('is-waiting');
      hint.textContent = 'In oriole this starts after five wrong PINs.';
      say(`Try again in 0:0${seconds}`, false);
      spoken.textContent = `Too many tries. Try again in ${seconds} seconds.`;
      const stop = every(demo, 1000, () => {
        seconds -= 1;
        arc.setAttribute('stroke-dasharray', `${(seconds / WAIT) * 100} 100`);
        if (seconds) {
          help.textContent = `Try again in 0:0${seconds}`;
          return;
        }
        stop();
        for (const key of keys) key.disabled = false;
        lock.classList.remove('is-waiting');
        arc.setAttribute('stroke-dasharray', '100 100');
        say('oriole is locked.', false);
        spoken.textContent = 'You can try again now.';
        left = TRIES;
        busy = false;
      });
    }

    async function unlock() {
      const quiet = reduced();
      dots.dataset.effect = 'success';
      lock.classList.add('is-woken');
      spoken.textContent = 'Unlocked.';
      if (!quiet) await pause(MERGE_AND_RIPPLE);
      const focused = lock.contains(document.activeElement);
      chat.hidden = false;
      lock.inert = true;
      lock.classList.add('is-leaving');
      again.hidden = false;
      if (focused) again.focus({ preventScroll: true });
      await pause(quiet ? QUIET_CLEAR : CLEAR);
      lock.hidden = true;
      // Ready for next time, while nobody can see it.
      lock.classList.remove('is-leaving', 'is-woken');
      delete dots.dataset.effect;
      set('');
      left = TRIES;
      say('oriole is locked.', false);
      spoken.textContent = '';
      hint.textContent = firstHint;
    }

    for (const key of keys) key.addEventListener('click', () => press(key.dataset.key));

    piece.addEventListener('keydown', (event) => {
      if (lock.hidden || event.ctrlKey || event.altKey || event.metaKey) return;
      const name = /^[0-9]$/.test(event.key) ? event.key : { Backspace: 'erase', Escape: 'clear' }[event.key];
      if (!name) return;
      event.preventDefault();
      if (name !== 'clear') {
        if (!event.repeat || name === 'erase') press(name);
      } else if (!busy) set('');
    });

    again.addEventListener('click', () => {
      if (!lock.hidden) return;
      chat.hidden = true;
      again.hidden = true;
      lock.hidden = false;
      lock.inert = false;
      lock.classList.add('is-relocked');
      lock.focus({ preventScroll: true });
      busy = false;
    });

    // The light behind the mark drifts only while someone can see it.
    new IntersectionObserver((entries) => {
      piece.classList.toggle('is-seen', entries.at(-1).isIntersecting);
    }).observe(piece);
  });
}

// 14:00. Do not disturb on the rail: the menu, the bell that becomes a moon, the
// time that drains, and the one alert at the end. A second here is a minute.
import { after, arrive, every, openMenu, roll, whenNear } from './stage.js';

const MORNING = 8 * 60;
const DAY = 24 * 60;
/** Who writes while it is on, one every few seconds. */
const ARRIVALS = ['whatsapp', 'slack', 'whatsapp', 'gmail', 'whatsapp', 'whatsapp', 'gmail', 'whatsapp', 'whatsapp', 'gmail'];
const ARRIVAL = 4;

const clock = (minutes) => [Math.floor(minutes / 60) % 24, minutes % 60].map((part) => String(part).padStart(2, '0')).join(':');

/** The same words as summary() in dnd.rs. */
function summary(names) {
  const last = names.at(-1);
  return `New messages in ${names.length > 1 ? `${names.slice(0, -1).join(', ')} and ${last}` : last}`;
}

export function setUpDnd() {
  whenNear('[data-demo="dnd"]', (demo) => {
    const piece = demo.querySelector('.app-piece');
    const button = demo.querySelector('[data-bell]');
    const picture = button.querySelector('.dnd');
    const time = picture.querySelector('.dnd-time');
    const arc = picture.querySelector('.dnd-arc');
    const alert = demo.querySelector('.win-toast');
    const tiles = [...demo.querySelectorAll('[data-tile]')];
    /** Minutes since midnight. It only moves while Do not disturb is on. */
    let now = 14 * 60;
    let state = null;
    let stopClock;
    let stopLeaving;

    function drawArc() {
      const left = Math.max(0, (state.until - now) / (state.until - state.from));
      arc.setAttribute('stroke-dasharray', `${(left * 100).toFixed(2)} 100`);
      arc.setAttribute('stroke-dashoffset', ((left - 1) * 100).toFixed(2));
    }

    function label() {
      const until = state?.until ? `until ${clock(state.until)}` : 'until you turn it off';
      button.setAttribute('aria-label', state ? `Do not disturb, ${until}` : 'Do not disturb');
      button.setAttribute('aria-pressed', String(!!state));
    }

    function turnOn(until) {
      state = { from: now, until, names: new Set(), seconds: 0 };
      hideAlert();
      time.toggleAttribute('data-off', until === null);
      if (until !== null) drawArc();
      picture.classList.add('is-on', 'is-animated');
      label();
      stopClock = every(demo, 1000, tick);
    }

    function tick() {
      now += 1;
      state.seconds += 1;
      if (state.seconds % ARRIVAL === 0) message(ARRIVALS[state.seconds / ARRIVAL - 1]);
      if (state.until === null) return;
      drawArc();
      if (now >= state.until) turnOff();
    }

    /** Badges still count. Slack's page gives no number, so oriole shows a dot. */
    function message(service) {
      const tile = tiles.find((candidate) => candidate.dataset.tile === service);
      if (!tile) return;
      state.names.add(tile.dataset.name);
      const badge = tile.querySelector('.aw-badge');
      if (badge.hidden) {
        badge.hidden = false;
        arrive(badge);
      } else if (badge.textContent) roll(badge, String(Number(badge.lastElementChild.textContent) + 1));
    }

    function turnOff() {
      stopClock();
      // In the rail's order, as oriole names them.
      const names = tiles.map((tile) => tile.dataset.name).filter((name) => state.names.has(name));
      state = null;
      picture.classList.remove('is-on');
      label();
      if (names.length) showAlert(summary(names));
    }

    function showAlert(text) {
      alert.querySelector('[data-text]').textContent = text;
      alert.hidden = false;
      arrive(alert, { x: 24, duration: 240 });
      stopLeaving = after(demo, 8000, hideAlert, () => alert.matches(':hover, :focus-within'));
    }

    function hideAlert() {
      stopLeaving?.();
      if (alert.contains(document.activeElement)) button.focus({ preventScroll: true });
      alert.hidden = true;
    }

    const on = (text, until) => ({ text, run: () => turnOn(until) });
    const extend = (text, minutes) => ({
      text,
      run: () => {
        state.until += minutes;
        drawArc();
        label();
      },
    });

    button.addEventListener('click', () => {
      if (button.getAttribute('aria-expanded') === 'true') return;
      const morning = Math.ceil((now - MORNING) / DAY) * DAY + MORNING;
      // The entries of entries() in dnd.rs.
      openMenu(button, piece, state ? [
        state.until ? `On until ${clock(state.until)}` : 'On until you turn it off',
        null,
        { text: 'Turn off', run: turnOff },
        ...(state.until ? [extend('Extend by 30 minutes', 30), extend('Extend by 1 hour', 60)] : []),
      ] : [
        on('For 30 minutes', now + 30),
        on('For 1 hour', now + 60),
        on('For 2 hours', now + 120),
        on('For 8 hours', now + 480),
        on('Until tomorrow morning', morning),
        null,
        on('Until I turn it off', null),
      ], { look: 'menu--windows', side: true });
    });
    alert.querySelector('[data-close]').addEventListener('click', hideAlert);
  });
}

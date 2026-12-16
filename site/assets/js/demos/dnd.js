// 14:00. Do not disturb: the dial and its card, the countdown in the title bar,
// the bell that becomes a moon, its quick menu, and the one alert at the end.
// A second here is a minute.
import { showCountdown } from './countdown.js';
import { createDial } from './dial.js';
import { lengthText, LONGEST } from './dial-scale.js';
import { after, arrive, every, onContextMenu, openMenu, roll, whenNear } from './stage.js';

const QUICK = [30, 60, 120, 480];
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

    const card = demo.querySelector('.dnd-card');
    const status = card.querySelector('[data-state]');
    const chips = card.querySelector('[data-chips]');
    const main = card.querySelector('[data-main]');
    const off = card.querySelector('[data-off-button]');
    const pill = demo.querySelector('.aw-count');
    /** The length someone turned the dial to. Null: it shows the time left, or the last length. */
    let picked = null;
    let last = 90;
    const dial = createDial(card.querySelector('[role="slider"]'), (length) => {
      picked = length;
      showCard();
    });
    const until = () => (state.until === null ? 'until you turn it off' : `until ${clock(state.until)}`);

    /** The card's words and buttons, as in DndControls.svelte. */
    function showCard() {
      const live = state && picked === null;
      const left = live && state.until !== null ? state.until - now : null;
      const length = picked ?? left ?? last;
      dial.set(length, live ? until() : `until ${clock(now + length)}`, live && state.until === null);
      status.textContent = state ? `On ${until()}` : 'Off';
      main.hidden = !!live;
      main.textContent = `${state ? 'Update to' : 'Turn on for'} ${lengthText(length)}`;
      off.hidden = !state;
      const more = left === null ? 'quick' : 'more';
      if (chips.dataset.chips === more) return;
      chips.dataset.chips = more;
      chips.setAttribute('aria-label', left === null ? 'Quick lengths' : 'Add time');
      chips.replaceChildren(...(left === null ? QUICK : [15, 60]).map((minutes) => {
        const chip = document.createElement('button');
        chip.type = 'button';
        chip.className = 'ap-button ap-button--soft';
        chip.textContent = `${left === null ? '' : '+'}${lengthText(minutes)}`;
        chip.addEventListener('click', () => {
          if (left !== null) return extend(minutes);
          picked = minutes;
          showCard();
        });
        return chip;
      }));
    }

    function openCard() {
      picked = null;
      card.hidden = false;
      button.setAttribute('aria-expanded', 'true');
      arrive(card, { y: 8, duration: 240 });
      showCard();
      card.querySelector('[role="slider"]').focus({ preventScroll: true });
    }

    function closeCard() {
      if (card.hidden) return;
      if (card.contains(document.activeElement)) button.focus({ preventScroll: true });
      card.hidden = true;
      button.setAttribute('aria-expanded', 'false');
    }

    function extend(minutes) {
      state.until = Math.min(now + LONGEST, state.until + minutes);
      showTime();
      label();
      if (!card.hidden) showCard();
    }

    function showTime() {
      if (state.until !== null) drawArc();
      showCountdown(pill, state.until === null ? null : (state.until - now) * 60, (state.until - state.from) * 60);
    }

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
      const changed = state;
      stopClock?.();
      state = { from: now, until, names: changed?.names ?? new Set(), seconds: changed?.seconds ?? 0 };
      if (until !== null && until - now <= LONGEST) last = until - now;
      picked = null;
      hideAlert();
      time.toggleAttribute('data-off', until === null);
      if (!changed) arrive(pill, { duration: 240 });
      showTime();
      closeCard();
      picture.classList.add('is-on', 'is-animated');
      label();
      stopClock = every(demo, 1000, tick);
    }

    function tick() {
      now += 1;
      state.seconds += 1;
      if (state.seconds % ARRIVAL === 0) message(ARRIVALS[state.seconds / ARRIVAL - 1]);
      if (state.until !== null && now >= state.until) return turnOff();
      showTime();
      if (!card.hidden && picked === null) showCard();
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
      picked = null;
      showCountdown(pill);
      if (!card.hidden) showCard();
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
    const add = (text, minutes) => ({ text, run: () => extend(minutes) });

    function openQuickMenu() {
      closeCard();
      const morning = Math.ceil((now - MORNING) / DAY) * DAY + MORNING;
      // The entries of entries() in dnd.rs.
      openMenu(button, piece, state ? [
        state.until ? `On until ${clock(state.until)}` : 'On until you turn it off',
        null,
        { text: 'Turn off', run: turnOff },
        ...(state.until ? [add('Extend by 30 minutes', 30), add('Extend by 1 hour', 60)] : []),
      ] : [
        on('For 30 minutes', now + 30),
        on('For 1 hour', now + 60),
        on('For 2 hours', now + 120),
        on('For 8 hours', now + 480),
        on('Until tomorrow morning', morning),
        null,
        on('Until I turn it off', null),
      ], { look: 'menu--windows', side: true });
    }

    button.addEventListener('click', () => (card.hidden ? openCard() : closeCard()));
    pill.addEventListener('click', () => card.hidden && openCard());
    onContextMenu(button, openQuickMenu);
    main.addEventListener('click', () => turnOn(now + (picked ?? last)));
    off.addEventListener('click', () => {
      turnOff();
      closeCard();
    });
    card.querySelector('[data-morning]').addEventListener('click', () => turnOn(Math.ceil((now + 1 - MORNING) / DAY) * DAY + MORNING));
    card.querySelector('[data-forever]').addEventListener('click', () => turnOn(null));
    card.addEventListener('keydown', (event) => {
      if (event.key !== 'Escape') return;
      event.stopPropagation();
      closeCard();
    });
    showCard();
    alert.querySelector('[data-close]').addEventListener('click', hideAlert);
  });
}

// 20:00. One alert, as Windows draws it, with and without the sender and text.
// The words are the ones banner() in notifications/mod.rs sends to Windows.
import { arrive, crossfade, reduced, setUpSwitch, whenNear } from './stage.js';

/** Google Classroom has no alerts in oriole, so it isn't here. */
const ALERTS = [
  { icon: 'whatsapp', service: 'WhatsApp', generic: 'New message', sender: 'Ayesha', text: 'Are we still on for 8?' },
  { icon: 'discord', service: 'Discord', generic: 'New message', sender: 'Kofi', text: 'Game night starts in ten' },
  { icon: 'gmail', service: 'Gmail', generic: 'New email', sender: 'Priya', text: 'Notes from today, as promised' },
  { icon: 'slack', service: 'Slack', generic: 'New message', sender: 'Mateo', text: 'Slides are ready for tomorrow' },
  { icon: 'outlook', service: 'Outlook', generic: 'New email', sender: 'Sofia', text: 'Slides, second version' },
];

export function setUpAlerts() {
  whenNear('[data-demo="alerts"]', (demo) => {
    const place = demo.querySelector('.desk-toasts');
    const opens = demo.querySelector('[data-opens]');
    const app = demo.querySelector('[data-app]');
    const again = demo.querySelector('[data-again]');
    let index = 0;
    let previews = false;
    let toast = place.firstElementChild;

    function write(words) {
      const alert = ALERTS[index];
      words.querySelector('b').textContent = previews ? alert.sender : alert.service;
      words.querySelector('[data-text]').textContent = previews ? alert.text : alert.generic;
      const via = words.querySelector('small');
      via.hidden = !previews;
      via.textContent = `via ${alert.service}`;
    }

    function leave(old) {
      old.inert = true;
      old.classList.add('is-fading');
      old.animate([{}, { opacity: 0 }], { duration: 160, easing: 'ease', fill: 'forwards' }).onfinish = () => old.remove();
    }

    function send() {
      const next = toast.cloneNode(true);
      next.inert = false;
      next.classList.remove('is-fading');
      index = (index + 1) % ALERTS.length;
      next.querySelector('[data-open] img').src = `assets/services/${ALERTS[index].icon}.svg`;
      write(next);
      if (toast.isConnected) leave(toast);
      place.append(next);
      const width = reduced() ? 0 : next.offsetWidth;
      arrive(next, { x: width, duration: 240 });
      toast = next;
      app.classList.add('win-dot');
      opens.textContent = '';
    }

    setUpSwitch(demo.querySelector('[role="switch"]'), (on) => {
      previews = on;
      if (!toast.isConnected) return;
      const words = toast.querySelector('.win-toast-words');
      crossfade(words, () => write(words), 160);
      arrive(words);
    });

    again.addEventListener('click', send);

    place.addEventListener('click', (event) => {
      const open = event.target.closest('[data-open]');
      if (!open && !event.target.closest('[data-close]')) return;
      opens.textContent = open ? `Opens ${ALERTS[index].service} in oriole` : '';
      // The message has been seen, so the dot on the taskbar goes too.
      if (open) app.classList.remove('win-dot');
      if (toast.contains(document.activeElement)) again.focus({ preventScroll: true });
      leave(toast);
    });
  });
}

// What changes on a Mac: the keys, a few words, which download comes first and
// the drawn title bars (app-mock.css reads .is-mac). The HTML is for Windows,
// and stays so without scripts.
import { platformOf } from './release.js';

/** Draws the keycaps of every [data-keys-mac] again, with the Mac's keys. */
export function showMacKeys(root) {
  for (const keys of root.querySelectorAll('[data-keys-mac]')) {
    keys.replaceChildren(...keys.dataset.keysMac.split(' ').map((key) => {
      const cap = keys.ownerDocument.createElement('kbd');
      cap.textContent = key;
      return cap;
    }));
  }
}

export function setUpPlatform() {
  if (platformOf(navigator) !== 'mac') return;
  document.documentElement.classList.add('is-mac');
  showMacKeys(document);
  for (const element of document.querySelectorAll('[data-mac]')) element.textContent = element.dataset.mac;
  for (const element of document.querySelectorAll('[data-mac-label]')) element.setAttribute('aria-label', element.dataset.macLabel);

  // The buttons lead to the Mac's file, and the small link beside the first one to the other.
  const windows = document.querySelector('[data-download="windows"]');
  const mac = document.querySelector('[data-download="mac"]');
  const also = document.querySelector('[data-also]');
  if (!windows || !mac || !also) return;
  for (const button of document.querySelectorAll('[data-download=""]')) {
    button.textContent = 'Download for Mac';
    button.href = mac.href;
  }
  also.textContent = 'Windows';
  also.dataset.download = 'windows';
  also.href = windows.href;

  const card = document.querySelector('[data-card="mac"]');
  card.parentElement.prepend(card);
}

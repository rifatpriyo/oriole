// The changelog page's own entry point: the nav, and the version in view marked
// in the list on the left.
import { setUpNav } from './nav.js';

document.documentElement.classList.add('js');
setUpNav();

const links = new Map([...document.querySelectorAll('.versions a')].map((link) => [link.hash.slice(1), link]));
// The newest one, until the page has scrolled.
links.values().next().value?.setAttribute('aria-current', 'true');

// The entry being read is the one that crosses a line near the top.
const observer = new IntersectionObserver((entries) => {
  const entry = entries.find((one) => one.isIntersecting)?.target;
  if (!entry) return;
  for (const link of links.values()) link.removeAttribute('aria-current');
  links.get(entry.getAttribute('aria-labelledby'))?.setAttribute('aria-current', 'true');
}, { rootMargin: '-25% 0px -75% 0px' });
for (const entry of document.querySelectorAll('.entry')) observer.observe(entry);

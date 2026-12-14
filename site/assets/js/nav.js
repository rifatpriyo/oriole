// The navigation bar: an edge once the page has scrolled, and the Menu button
// that opens the links on small screens.

export function setUpNav() {
  const nav = document.querySelector('[data-nav]');
  if (!nav) return;

  // A strip 8 px tall at the top of the page. Once it is off screen, the page
  // has scrolled, and nothing has to listen to the scroll itself.
  const top = document.createElement('div');
  top.className = 'nav-top';
  document.body.prepend(top);
  new IntersectionObserver(([entry]) => nav.classList.toggle('is-scrolled', !entry.isIntersecting)).observe(top);

  const toggle = nav.querySelector('.nav-toggle');
  const links = nav.querySelector('.nav-links');
  const isOpen = () => toggle.getAttribute('aria-expanded') === 'true';
  const open = (value) => {
    toggle.setAttribute('aria-expanded', String(value));
    nav.classList.toggle('is-open', value);
  };

  toggle.addEventListener('click', () => open(!isOpen()));
  links.addEventListener('click', (event) => {
    if (event.target.closest('a')) open(false);
  });
  document.addEventListener('click', (event) => {
    if (isOpen() && !links.contains(event.target) && !toggle.contains(event.target)) open(false);
  });
  document.addEventListener('keydown', (event) => {
    if (event.key !== 'Escape' || !isOpen()) return;
    const inside = links.contains(document.activeElement);
    open(false);
    if (inside) toggle.focus();
  });
}

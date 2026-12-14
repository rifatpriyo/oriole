// The two movements the site shares with oriole: the hop, and an icon filling
// with its colour. The keyframes are in site.css.

const reduced = window.matchMedia('(prefers-reduced-motion: reduce)');

/** One small bounce. Nothing under reduced motion. */
export function hop(element) {
  if (!element || reduced.matches) return;
  element.classList.remove('is-hopping');
  // Reading the layout lets the same animation start again.
  void element.offsetWidth;
  element.classList.add('is-hopping');
}

/**
 * Turns a .fill-icon grey and fills it with colour from the bottom. Under
 * reduced motion the colour fades in instead. Returns a function that stops
 * early and puts the icon back.
 */
export function playFill(icon, done) {
  const copy = icon.querySelector('img').cloneNode();
  copy.classList.add('fill-copy');
  const stop = () => {
    copy.remove();
    icon.classList.remove('is-filling');
  };
  copy.addEventListener('animationend', () => {
    stop();
    done?.();
  });
  icon.append(copy);
  icon.classList.add('is-filling');
  return stop;
}

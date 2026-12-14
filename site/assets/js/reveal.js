// Sections fade in as they scroll into view. scroll.css does it where the
// browser has scroll timelines. Elsewhere each one fades in once, from here.

/** Calls back once, when the element's top is a given share of the way up the screen. */
export function whenSeen(element, callback, share = 0.12) {
  if (!('IntersectionObserver' in window)) {
    callback();
    return;
  }
  const observer = new IntersectionObserver((entries) => {
    if (!entries.some((entry) => entry.isIntersecting)) return;
    observer.disconnect();
    callback();
  }, { rootMargin: `0px 0px ${-100 * share}% 0px` });
  observer.observe(element);
}

export function setUpReveal() {
  const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  if (CSS.supports('animation-timeline: view()') && !reduced) return;
  for (const element of document.querySelectorAll('[data-reveal]')) {
    // What is on screen when the page opens is left alone, so nothing blinks.
    if (element.getBoundingClientRect().top < window.innerHeight) element.removeAttribute('data-reveal');
    else whenSeen(element, () => element.classList.add('is-in'));
  }
}

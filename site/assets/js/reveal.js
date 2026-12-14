// Sections fade in once, the first time they scroll into view. What is on
// screen when the page opens is left alone, so nothing blinks.

/** Calls back once, when the element first scrolls into view. */
export function whenSeen(element, callback) {
  if (!('IntersectionObserver' in window)) {
    callback();
    return;
  }
  const observer = new IntersectionObserver((entries) => {
    if (!entries.some((entry) => entry.isIntersecting)) return;
    observer.disconnect();
    callback();
  }, { rootMargin: '0px 0px -12% 0px' });
  observer.observe(element);
}

export function setUpReveal() {
  for (const element of document.querySelectorAll('[data-reveal]')) {
    if (element.getBoundingClientRect().top < window.innerHeight) element.removeAttribute('data-reveal');
    else whenSeen(element, () => element.classList.add('is-in'));
  }
}

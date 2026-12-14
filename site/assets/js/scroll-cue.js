// The wheel hint in the hero. scroll.css turns its wheel and fades it with the
// scroll. This hides it when there is nothing to hint at, nudges the wheel if
// nobody has scrolled, and fades the hint where scroll.css can't.

const IDLE_MS = 3000;

export function setUpScrollCue() {
  const cue = document.querySelector('[data-scroll-cue]');
  const frame = document.querySelector('.hero .app-frame');
  if (!cue || !frame) return;

  // Nothing is out of sight when the whole window fits on the first screen.
  const figure = frame.closest('.hero-figure');
  const place = () => {
    const bottom = figure.getBoundingClientRect().top + window.scrollY + frame.offsetHeight;
    cue.classList.toggle('is-needless', bottom <= window.innerHeight);
  };
  window.addEventListener('resize', place);
  place();

  let timer;
  let touched = false;
  const cancel = () => {
    touched = true;
    clearTimeout(timer);
  };
  const scrolled = () => {
    cancel();
    cue.classList.add('is-done');
  };
  if (window.scrollY > 0) {
    scrolled();
    return;
  }
  window.addEventListener('scroll', scrolled, { passive: true, once: true });
  window.addEventListener('keydown', cancel, { once: true });
  window.addEventListener('pointerdown', cancel, { once: true });

  // One nudge, some time after the hero has arrived. The class is never taken
  // off, so it can't happen twice.
  Promise.all(frame.getAnimations().map((animation) => animation.finished)).then(() => {
    if (!touched) timer = setTimeout(() => cue.classList.add('is-nudging'), IDLE_MS);
  }, () => {});
}

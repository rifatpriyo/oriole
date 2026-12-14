// The small clock beside the chapters: the time of the one most in view.
import { roll } from './stage.js';

export function setUpChapterClock() {
  const clock = document.querySelector('[data-clock]');
  if (!clock) return;
  // The chapter most in view is the one that crosses the middle of the screen.
  const observer = new IntersectionObserver((entries) => {
    const chapter = entries.find((entry) => entry.isIntersecting)?.target;
    if (chapter) roll(clock, chapter.dataset.time);
  }, { rootMargin: '-50% 0px -50% 0px' });
  for (const chapter of document.querySelectorAll('[data-time]')) observer.observe(chapter);
}

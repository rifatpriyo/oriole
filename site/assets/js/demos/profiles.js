// 09:15. Two services with two accounts, one of them open. What is typed in the
// other stays, because oriole keeps its page loaded.
import { arrive, setUpRadios, whenNear } from './stage.js';

export function setUpProfiles() {
  whenNear('[data-demo="profiles"]', (demo) => {
    const profiles = [...demo.querySelectorAll('[data-profile]')];
    const draft = demo.querySelector('input');
    const kept = demo.querySelector('[data-kept]');
    let left = false;

    const open = setUpRadios(demo.querySelector('[role="radiogroup"]'), (value) => {
      for (const profile of profiles) profile.classList.toggle('is-selected', profile.dataset.profile === value);
      if (value === 'classroom') {
        left = draft.value.trim() !== '';
        kept.textContent = '';
      } else if (left) {
        kept.textContent = 'Still here when you come back.';
        arrive(kept, { y: 4 });
      }
    });
    // Clicking a page or typing in it opens that service.
    for (const profile of profiles) {
      for (const type of ['click', 'focusin']) profile.addEventListener(type, () => open(profile.dataset.profile));
    }
  });
}

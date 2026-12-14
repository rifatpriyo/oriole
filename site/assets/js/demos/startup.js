// 08:30. The startup settings above a corner of the taskbar. Every switch works
// on its own, as in oriole, and the tray icon hops when oriole may start there.
import { hop } from '../motion.js';
import { setUpSwitch, whenNear } from './stage.js';

export function setUpStartup() {
  whenNear('[data-demo="startup"]', (demo) => {
    for (const button of demo.querySelectorAll('[role="switch"]')) {
      setUpSwitch(button, (on) => {
        if (on && button.matches('[data-start]')) hop(demo.querySelector('[data-tray]'));
      });
    }
  });
}

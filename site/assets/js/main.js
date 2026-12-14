// The page's entry point. It wires the modules together and does nothing else.
import { setUpChapterClock } from './demos/chapters.js';
import { setUpAppWindows } from './mock-window.js';
import { setUpNav } from './nav.js';
import { setUpOtherSystem, setUpRelease } from './release.js';
import { setUpReveal } from './reveal.js';
import { setUpScrollCue } from './scroll-cue.js';
import { setUpServiceStrip } from './service-strip.js';

document.documentElement.classList.add('js');

setUpNav();
setUpAppWindows();
setUpReveal();
setUpScrollCue();
setUpServiceStrip();
setUpChapterClock();
setUpOtherSystem();
setUpRelease();

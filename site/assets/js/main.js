// The page's entry point. It wires the modules together and does nothing else.
import { setUpAppWindows } from './mock-window.js';
import { setUpNav } from './nav.js';
import { setUpOtherSystem, setUpRelease } from './release.js';
import { setUpReveal } from './reveal.js';
import { setUpServiceStrip } from './service-strip.js';

document.documentElement.classList.add('js');

setUpNav();
setUpAppWindows();
setUpReveal();
setUpServiceStrip();
setUpOtherSystem();
setUpRelease();

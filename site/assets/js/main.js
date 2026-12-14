// The page's entry point. It wires the modules together and does nothing else.
import { setUpAppWindows } from './mock-window.js';
import { setUpNav } from './nav.js';
import { setUpOtherSystem, setUpRelease } from './release.js';
import { setUpReveal } from './reveal.js';

document.documentElement.classList.add('js');

setUpNav();
setUpAppWindows();
setUpReveal();
setUpOtherSystem();
setUpRelease();

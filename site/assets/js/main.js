// The page's entry point. It wires the modules together and does nothing else.
import { setUpClosing } from './closing.js';
import { setUpAlerts } from './demos/alerts.js';
import { setUpChapterClock } from './demos/chapters.js';
import { setUpDnd } from './demos/dnd.js';
import { setUpDownloads } from './demos/downloads.js';
import { setUpFind } from './demos/find.js';
import { setUpHistory } from './demos/history.js';
import { setUpLittleThings } from './demos/little-things.js';
import { setUpLock } from './demos/lock.js';
import { setUpProfiles } from './demos/profiles.js';
import { setUpReach } from './demos/reach.js';
import { setUpStartup } from './demos/startup.js';
import { setUpThemes } from './demos/themes.js';
import { setUpMemory } from './memory.js';
import { setUpAppWindows } from './mock-window.js';
import { setUpNav } from './nav.js';
import { setUpPlatform } from './platform.js';
import { setUpOtherSystem, setUpRelease } from './release.js';
import { setUpReveal } from './reveal.js';
import { setUpScrollCue } from './scroll-cue.js';
import { setUpServiceStrip } from './service-strip.js';

document.documentElement.classList.add('js');
// The figures are only pictures until their scripts are here.
for (const demo of document.querySelectorAll('[data-demo]')) demo.inert = false;

setUpPlatform();
setUpNav();
setUpAppWindows();
setUpReveal();
setUpScrollCue();
setUpServiceStrip();
setUpChapterClock();
setUpStartup();
setUpProfiles();
setUpFind();
setUpDownloads();
setUpDnd();
setUpHistory();
setUpLock();
setUpAlerts();
setUpLittleThings();
setUpThemes();
setUpReach();
setUpMemory();
setUpClosing();
setUpOtherSystem();
setUpRelease();

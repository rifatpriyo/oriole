import './app.css';
import { mount } from 'svelte';
import App from './App.svelte';
import { isMac } from '$lib/platform';
import { railPosition } from '$lib/rail.svelte';
import { applyStoredTheme } from '$lib/theme.svelte';

// The stylesheets have a few rules of their own for the Mac's window.
if (isMac) document.documentElement.dataset.platform = 'macos';
// Apply the last theme and rail position before mounting so start-up does not flash the defaults.
applyStoredTheme();
railPosition.restore();
// Locked until Rust says otherwise (lock.svelte.ts), so nothing shows too soon.
document.documentElement.dataset.locked = 'true';

// A Mac app has no Reload and Inspect on a right click. Text keeps its menu.
if (isMac) {
  addEventListener('contextmenu', (event) => {
    const target = event.target instanceof Element ? event.target : null;
    if (!target?.closest('input, textarea') && !getSelection()?.toString()) event.preventDefault();
  });
}

mount(App, { target: document.getElementById('app')! });

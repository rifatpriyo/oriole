import './app.css';
import { mount } from 'svelte';
import App from './App.svelte';
import { railPosition } from '$lib/rail.svelte';
import { applyStoredTheme } from '$lib/theme.svelte';

// Apply the last theme and rail position before mounting so start-up does not flash the defaults.
applyStoredTheme();
railPosition.restore();
// Locked until Rust says otherwise (lock.svelte.ts), so nothing shows too soon.
document.documentElement.dataset.locked = 'true';

mount(App, { target: document.getElementById('app')! });

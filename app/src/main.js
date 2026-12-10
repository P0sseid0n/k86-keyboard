import '@fontsource/inter/400.css';
import '@fontsource/inter/600.css';
import '@fontsource/inter/700.css';
import './app.css';
import { mount } from 'svelte';
import { getCurrentWindow } from '@tauri-apps/api/window';
import App from './App.svelte';
import Bandeja from './lib/Bandeja.svelte';

// no browser menu (Back, Reload, Inspect) on right click
addEventListener('contextmenu', e => e.preventDefault());

// the same page serves the main window and the tray icon's small window
const raiz = getCurrentWindow().label === 'bandeja' ? Bandeja : App;
mount(raiz, { target: document.getElementById('raiz') });

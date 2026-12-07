import '@fontsource/inter/400.css';
import '@fontsource/inter/600.css';
import '@fontsource/inter/700.css';
import './app.css';
import { mount } from 'svelte';
import { getCurrentWindow } from '@tauri-apps/api/window';
import App from './App.svelte';
import Bandeja from './lib/Bandeja.svelte';

// sem o menu do navegador (Voltar, Atualizar, Inspecionar) no clique direito
addEventListener('contextmenu', e => e.preventDefault());

// a mesma página serve a janela principal e a janelinha do ícone da bandeja
const raiz = getCurrentWindow().label === 'bandeja' ? Bandeja : App;
mount(raiz, { target: document.getElementById('raiz') });

import { mount } from 'svelte';
import { getCurrentWindow } from '@tauri-apps/api/window';
import './app.css';
import Notch from './Notch.svelte';
import Settings from './Settings.svelte';
import { applyUnit } from './lib/scale';

applyUnit();
window.addEventListener('resize', applyUnit);

const label = getCurrentWindow().label;
const Root = label === 'settings' ? Settings : Notch;

mount(Root, { target: document.getElementById('app')! });

import doorway from '../assets/brand/burrow-mark-96.png';
import { onMount } from 'solid-js';
import { appIcon, ensureCustomIcons } from '../store/customIcons';

/** App identity only; decorative doorway illustrations keep their own assets. */
export function BurrowMark() {
  onMount(ensureCustomIcons);
  return <img class="burrow-mark" src={appIcon() ?? doorway} alt="" aria-hidden="true" draggable={false}/>;
}

export function applyUnit(): void {
  const scale = window.devicePixelRatio || 1;
  const pixel = Math.max(1, Math.round(scale * 2));
  document.documentElement.style.setProperty('--u', `${pixel / scale}px`);
}

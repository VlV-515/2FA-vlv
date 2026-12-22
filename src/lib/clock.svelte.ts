/** The current second. One timer for every countdown, and none while the window is hidden. */
export const clock = $state({ now: Date.now() / 1000 });

let timer = 0;
function tick() {
  clearTimeout(timer);
  const now = Date.now();
  clock.now = now / 1000;
  if (!document.hidden) timer = window.setTimeout(tick, 1005 - (now % 1000));
}
document.addEventListener('visibilitychange', tick);
tick();

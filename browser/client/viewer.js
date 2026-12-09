import RFB from '@novnc/novnc';

const screen = document.querySelector('main');
const status = document.querySelector('[role=status]');
const endpoint = new URL('/browser/connect', location.href);
endpoint.protocol = location.protocol === 'https:' ? 'wss:' : 'ws:';
const session = new RFB(screen, endpoint.href);
session.scaleViewport = true;
session.resizeSession = true;
// Request stronger compression for continuously changing areas of the guest display.
session.qualityLevel = 3;
session.compressionLevel = 6;
let connected = false;
function connection(value) {
  connected = value;
  if (window.parent !== window) window.parent.postMessage({type:'menger-browser-connection', connected}, location.origin);
}
window.addEventListener('message', event => {
  if (!connected || event.origin !== location.origin || event.source !== window.parent ||
      event.data?.type !== 'menger-browser-input') return;
  if (event.data.kind === 'enter') {
    session.sendKey(0xff0d, 'Enter');
  } else if (event.data.kind === 'text' && typeof event.data.text === 'string' && event.data.text.length <= 2048) {
    for (const char of event.data.text) {
      const point = char.codePointAt(0);
      if (point >= 0x20 && point !== 0x7f) session.sendKey(point <= 0xff ? point : 0x01000000 | point);
    }
  }
});
session.addEventListener('connect', () => {
  connection(true);
  status.hidden = true;
  session.focus();
});
session.addEventListener('disconnect', () => {
  connection(false);
  status.hidden = false;
  status.textContent = 'Session ended. Close and reopen the browser to start a new session.';
});
window.addEventListener('pagehide', () => session.disconnect(), {once:true});

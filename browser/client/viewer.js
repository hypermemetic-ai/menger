import RFB from '@novnc/novnc';

const screen = document.querySelector('main');
const status = document.querySelector('[role=status]');
const endpoint = new URL('/browser/connect', location.href);
endpoint.protocol = location.protocol === 'https:' ? 'wss:' : 'ws:';
const session = new RFB(screen, endpoint.href);
session.scaleViewport = true;
session.resizeSession = true;
session.addEventListener('connect', () => {
  status.hidden = true;
  session.focus();
});
session.addEventListener('disconnect', () => {
  status.hidden = false;
  status.textContent = 'Session ended. Close and reopen the browser to start a new session.';
});
window.addEventListener('pagehide', () => session.disconnect(), {once:true});

// The destination stays in the fragment. The visitor contacts the site directly.
try {
  const destination = new URL(decodeURIComponent(location.hash.slice(1)));
  if (destination.protocol !== 'https:' || destination.username || destination.password) {
    throw new Error('Expected an HTTPS address.');
  }
  const frame = document.createElement('iframe');
  frame.title = destination.hostname;
  frame.sandbox = 'allow-scripts allow-forms';
  frame.referrerPolicy = 'no-referrer';
  frame.src = destination.href;
  document.body.append(frame);
} catch {
  document.body.append('Enter an HTTPS website address.');
}

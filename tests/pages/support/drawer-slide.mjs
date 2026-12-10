// APP-150 (the owner, 2026-12-09: "on mobile drawers should take up the whole page and slide from the right. the ux
// is like we are sliding to the right and then sliding back to the left"): a phone's drawer watched frame by frame
// while it comes and goes. `slide` starts a recorder in the page, does `act`, and answers each frame's drawer box
// (`shown` false once it has no box: out of the layout) and how far anything scrolls sideways: the document, and every
// scroller the drawer is inside.
// It records until the drawer has moved and then held still (or gone) for a quarter second, at most `ms`: a click
// that lands late on a loaded machine is still watched to its end.
export async function slide(page, selector, act, ms = 4000) {
  await page.evaluate(({ selector, ms }) => {
    const frames = (window.__slide = []);
    window.__slideDone = false;
    const until = performance.now() + ms;
    let moved = false, stillSince = null, last;
    const step = () => {
      const d = document.querySelector(selector);
      const r = d?.getClientRects().length ? d.getBoundingClientRect() : null;
      let sideways = document.scrollingElement.scrollWidth - innerWidth + scrollX;
      for (let e = d?.parentElement; e; e = e.parentElement) sideways = Math.max(sideways, e.scrollLeft);
      const f = { shown: !!r, left: r ? Math.round(r.left) : null, width: r ? Math.round(r.width) : null, sideways };
      frames.push(f);
      const key = f.shown + ":" + f.left;
      const now = performance.now();
      if (last !== undefined && key !== last) { moved = true; stillSince = now; }
      last = key;
      if ((moved && now - stillSince > 250) || now > until) { window.__slideDone = true; return; }
      requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
  }, { selector, ms });
  await act();
  await page.waitForFunction(() => window.__slideDone, null, { timeout: ms + 2000 });
  return page.evaluate(() => window.__slide);
}

/** In from the right edge: seen part-way in (its left edge past the middle of the way), then at 0, the page's width. */
export function cameFromTheRight(frames, width) {
  const seen = frames.filter((f) => f.shown);
  const last = seen.at(-1);
  return seen.some((f) => f.left > width / 4 && f.left < width) && seen.every((f) => f.left >= 0) && !!last && last.left === 0 && Math.abs(last.width - width) <= 1;
}

/** Out to the right edge: seen part-way out to the right, never left of 0, and at the end out of the layout. */
export function leftToTheRight(frames, width) {
  const seen = frames.filter((f) => f.shown);
  return seen.some((f) => f.left > width / 4) && seen.every((f) => f.left >= 0) && !frames.at(-1).shown;
}

export const sideways = (frames) => Math.max(...frames.map((f) => f.sideways));

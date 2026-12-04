// menger.sh's loading tile (DESIGN-72): the app's own — UI-20's "the descent", handed off by
// "lens opens" at calm pace — ported from ui/src/menger-tile.svelte, not redesigned. Owner,
// 2026-12-04, of a slow load of this page: "we have a decided loading icon. use that".
//
// A round lens of glass over the sponge's face, drawn in lines of light, falling inward without
// end: about (1/4, 1/4) the carpet is the same picture nine times nearer, so the zoom never
// resets. The rim bends what passes under it toward the middle, each of seven wavelengths a
// little further, so its edges split.
//
// This file is the first thing in the page's body, so it runs before any of the page is drawn,
// and it covers the page with its ground at once. home.js says when it has built the page
// (`menger:built`). Built within 200 ms: the cover goes and no lens was drawn; nothing else is
// waited for, so a load that is not slow is as it was. Otherwise the lens is drawn at page size
// over the word, and it stays until the page is built and its title face, Archivo, is in: someone
// already watching the lens is shown the page whole, not a headline that changes face a moment
// later. (The face alone never brings the lens: it is 76 KB, the script 18, and waiting for it
// drew the lens on a fast phone link.) The pictures are not waited for. On ready the zoom comes
// to rest (its speed falling evenly to nothing over 0.8 s), the rim's colour calms, and the page
// opens out from the lens as a widening circle while the drawing fades: the page starts at 1.0 s
// and is whole at 1.9 s. `mengerTile.done` settles then, and the hero's build starts on it.
//
// It never holds the page: without this file the page draws as it did; a home.js that fails or
// throws, a face that fails, a tab hidden when the page is ready, or 15 s under the lens each hand
// the page over; an error in here removes the cover; and the stylesheet hides a cover that is
// still there after 20 s. Reduced motion: one still frame and a plain 0.2 s cross-fade. No WebGL:
// the same window drawn once in lines, still. Afterwards it frees its program, shaders, buffer
// and context and removes its canvas. Colours are the page's (`--tile-*`, `--bg`, `--accent`),
// read when it is shown. The site's policy allows no inline style: every style here is a property
// set through the CSSOM, or a class of home.css.
(() => {
  "use strict";
  // ── the lens: ui/src/menger-tile.svelte's, as it is ─────────────────────────────────────────
  /** A page-sized lens: half the shorter side of what it covers, 120 to 440 px. */
  const PAGE = [0.5, 440];
  /** The longest a tile stays over a part that never says it is ready, in ms. */
  const LONGEST = 15000;
  /** The calm hand-off, "lens opens", in seconds: the page starts to show, the drawing is gone. */
  const OPEN = { page: 1.0, end: 1.6 };
  /** The page opening out from the lens: its time and its curve (the mockup's cubic-bezier(.45,0,.25,1)). */
  const WIDEN = 0.9;
  const sm = (a, b, x) => { x = Math.max(0, Math.min(1, (x - a) / (b - a))); return x * x * (3 - 2 * x); };
  function bezier(x1, y1, x2, y2) {
    const at = (a, b, t) => 3 * a * t * (1 - t) * (1 - t) + 3 * b * t * t * (1 - t) + t * t * t;
    return (x) => {
      let lo = 0, hi = 1, t = x;
      for (let i = 0; i < 24; i++) { if (at(x1, x2, t) < x) lo = t; else hi = t; t = (lo + hi) / 2; }
      return at(y1, y2, t);
    };
  }
  const widen = bezier(0.45, 0, 0.25, 1);

  /** No WebGL: the same window, three levels of the carpet's holes in [0, .5]², each [x, y, side]. */
  const FLAT = (() => {
    const r = [];
    (function holes(x, y, s, k) {
      if (k > 2 || x > 0.5 || y > 0.5 || x + s < 0 || y + s < 0) return;
      const h = s / 3;
      r.push([x + h, y + h, h]);
      for (let i = 0; i < 3; i++) for (let j = 0; j < 3; j++) if (i !== 1 || j !== 1) holes(x + i * h, y + j * h, h, k + 1);
    })(0, 0, 1, 0);
    return r;
  })();

  const FS = "precision highp float;\n" +
    "uniform vec4 uC;uniform float uW,uAmp,uFade,uPx,uDark,uZ,uSpan,uLit,uWin,uLw,uSh,uVis,uBoost,uRim;uniform vec2 uL;uniform vec3 uBg,uBody,uLight,uAcc;\n" +
    // the carpet at c (0..1), seen at Z: x the lines of light round its holes, each let in as it grows
    "vec2 carpet(vec2 c){vec2 o=c;float cell=1.,line=0.;for(int k=0;k<10;k++){float cp=cell*uSpan,hp=cp/3.;if(hp<4.*uVis)break;\n" +
    "    vec2 h=abs(o-.5)-1./6.;float dh=(length(max(h,0.))+min(max(h.x,h.y),0.))*cp;float vis=smoothstep(5.*uVis,16.*uVis,hp);\n" +
    "    line=max(line,(1.-smoothstep(.2,1.05,abs(dh)/uLw))*vis);\n" +
    "    vec2 dg=floor(o*3.);if(dg.x==1.&&dg.y==1.)return vec2(line,vis);o=o*3.-dg;cell/=3.;}return vec2(line,0.);}\n" +
    "vec3 colAt(vec2 rel){vec2 s=rel/uWin;vec2 c=.25+s*.25/uZ;vec2 m=carpet(c)*uLit;float r=length(s);\n" +
    // nearest the middle is brightest: the light falls off toward the rim
    "  float fall=.5+.5*exp(-r*r*1.6);vec3 col=mix(uBody,uLight,clamp((m.x*uBoost+m.y*.07)*fall,0.,1.));\n" +
    "  return mix(col,uAcc,clamp(1.-(r*uWin-1.5*uPx)/uPx,0.,1.)*uLit);}\n" +
    "void main(){vec2 rel=gl_FragCoord.xy-uC.xy;rel.y=-rel.y;vec2 q=abs(rel)-uC.zz+uC.w;float d=length(max(q,0.))+min(max(q.x,q.y),0.)-uC.w;\n" +
    "  if(d>0.){gl_FragColor=vec4(mix(uBg,vec3(0.),(.08+.24*uDark)*exp(-d/uSh)*smoothstep(uSh*3.4,0.,d)*uFade),1.);return;}\n" +
    "  vec2 n=sign(rel)*((q.x>0.&&q.y>0.)?normalize(q):(q.x>q.y?vec2(1.,0.):vec2(0.,1.)));\n" +
    "  float e=clamp(1.+d/uW,0.,1.),k=e*e*e;vec3 c;\n" +
    // the rim is a lens: the picture bent toward the middle, each of seven wavelengths a little further
    "  if(k>.003&&uAmp>.001){vec2 off=n*uW*uAmp*k;vec3 acc=vec3(0.),ws=vec3(0.);\n" +
    "    for(int i=0;i<7;i++){float t=float(i)/6.;vec3 wt=clamp(vec3(1.-2.*t,1.-abs(t-.5)*2.5,2.*t-1.),0.,1.);acc+=colAt(rel-off*(.6+.8*t))*wt;ws+=wt;}c=acc/ws;}\n" +
    "  else c=colAt(rel);\n" +
    "  float rim=pow(e,9.),lit=.25+.75*abs(dot(n*vec2(1.,-1.),uL));c=mix(c,vec3(1.),rim*lit*(.42+.3*uDark)*uRim);c*=1.-.3*pow(e,24.)*(1.-lit)*uRim;\n" +
    "  gl_FragColor=vec4(mix(uBg,c,uFade),1.);}\n";
  const VS = "attribute vec2 p;void main(){gl_Position=vec4(p,0.,1.);}";

  /** The lens in WebGL, drawn into `host` (px square): `{ ready({ page, done }), stop() }`, or null when
   *  there is no WebGL here. `o`: px, reduced, colours. */
  function descent(host, o) {
    const px = o.px, dpr = Math.min(globalThis.devicePixelRatio || 1, 2), M = Math.round(px * 0.22), S = px + 2 * M;
    const cv = document.createElement("canvas");
    cv.width = cv.height = Math.round(S * dpr);
    const place = (e) => { for (const [k, v] of [["position", "absolute"], ["left", `${-M}px`], ["top", `${-M}px`], ["width", `${S}px`], ["height", `${S}px`]]) e.style.setProperty(k, v); };
    place(cv);
    host.appendChild(cv);
    let gl = null;
    try { gl = cv.getContext("webgl", { antialias: false, alpha: false, depth: false, stencil: false, preserveDrawingBuffer: false }); } catch { gl = null; }
    if (!gl) { cv.remove(); return null; }
    let P = null, buf = null;
    function sh(t, s) { const x = gl.createShader(t); gl.shaderSource(x, s); gl.compileShader(x); if (!gl.getShaderParameter(x, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(x)); return x; }
    const U = {};
    try {
      P = gl.createProgram();
      gl.attachShader(P, sh(gl.VERTEX_SHADER, VS));
      gl.attachShader(P, sh(gl.FRAGMENT_SHADER, FS));
      gl.bindAttribLocation(P, 0, "p");
      gl.linkProgram(P);
      if (!gl.getProgramParameter(P, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(P));
      gl.useProgram(P);
      for (const n of ["uC", "uW", "uAmp", "uFade", "uPx", "uDark", "uZ", "uSpan", "uLit", "uWin", "uLw", "uSh", "uVis", "uBoost", "uRim", "uL", "uBg", "uBody", "uLight", "uAcc"]) U[n] = gl.getUniformLocation(P, n);
      buf = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, buf);
      gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
      gl.enableVertexAttribArray(0);
      gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    } catch (e) {
      console.warn("tile: no lens in WebGL —", e?.message ?? e);
      free();
      return null;
    }
    const W = cv.width, half = (px * dpr) / 2, win = half, c = o.colours;
    gl.uniform4f(U.uC, W / 2, W / 2, half, half); gl.uniform1f(U.uW, half * 0.26); gl.uniform1f(U.uWin, win); gl.uniform1f(U.uLw, Math.max(1.1, dpr * 1.05));
    gl.uniform1f(U.uSh, Math.min(9 * dpr, M * dpr * 0.28)); gl.uniform1f(U.uPx, dpr); gl.uniform1f(U.uDark, o.dark ? 1 : 0);
    gl.uniform3fv(U.uBg, c.bg); gl.uniform3fv(U.uBody, c.glass); gl.uniform3fv(U.uLight, c.light); gl.uniform3fv(U.uAcc, c.accent);
    // nine times nearer every PER seconds, at an even pace: the same picture again, so it loops as long as it must
    const PER = 7.5, AMP = 0.3, v = 1 / PER;
    let raf = 0, t0 = 0, seen = true, stopped = false, ph = 0, last = 0, H = null;
    const L = { fade: 0, amp: AMP, vis: 1, boost: 1, rim: 1, lit: 0 };
    function draw(s) {
      const Z = Math.pow(9, ph % 1);
      gl.uniform1f(U.uZ, Z); gl.uniform1f(U.uSpan, win * 4 * Z); gl.uniform1f(U.uLit, L.lit); gl.uniform1f(U.uVis, L.vis); gl.uniform1f(U.uBoost, L.boost); gl.uniform1f(U.uRim, L.rim);
      const la = -2.15 + 0.3 * Math.sin(s * 0.6);
      gl.uniform2f(U.uL, Math.cos(la), Math.sin(la)); gl.uniform1f(U.uAmp, L.amp); gl.uniform1f(U.uFade, L.fade);
      gl.viewport(0, 0, W, W); gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    }
    function tick() {
      const now = performance.now();
      raf = 0;
      if (stopped) return;
      if (!t0) { t0 = now; last = now; }
      const s = (now - t0) / 1000, dt = Math.min(0.1, (now - last) / 1000);
      last = now;
      if (H) {
        // at rest: the speed falls evenly to nothing over 0.8 s, so it moves on a little and stops
        const h = (now - H.at) / 1000, T = 0.8, u = Math.min(1, h / T);
        ph = H.ph + ((v * T) / 2) * (1 - (1 - u) * (1 - u));
        // the rim calms; then the drawing fades as the page opens from the lens
        L.amp = AMP * (1 - sm(0.6, 1.0, h)); L.rim = 1 - sm(0.8, 1.2, h); L.fade = 1 - sm(1.05, 1.55, h);
        if (!H.said && h >= OPEN.page) { H.said = true; H.page?.(); }
        if (h >= OPEN.end) { draw(s); const done = H.done; free(); done?.(); return; }
      } else { ph += dt * v; L.fade = sm(0, 0.3, s); L.lit = sm(0, 0.6, s); }
      draw(s);
      if (H || (seen && !document.hidden)) raf = requestAnimationFrame(tick);
    }
    function go() { if (!raf && !stopped && seen && !document.hidden && !o.reduced) raf = requestAnimationFrame(tick); }
    const obs = "IntersectionObserver" in globalThis ? new IntersectionObserver((e) => { seen = e[e.length - 1].isIntersecting; go(); }) : null;
    obs?.observe(cv);
    document.addEventListener("visibilitychange", go);
    // everything the tile made is freed, and the context with it
    function free() {
      stopped = true;
      if (raf) cancelAnimationFrame(raf);
      raf = 0;
      obs?.disconnect();
      document.removeEventListener("visibilitychange", go);
      if (gl) {
        if (buf) gl.deleteBuffer(buf);
        if (P) { for (const x of gl.getAttachedShaders(P) ?? []) { gl.detachShader(P, x); gl.deleteShader(x); } gl.deleteProgram(P); }
        gl.getExtension("WEBGL_lose_context")?.loseContext();
        gl = null;
      }
      cv.remove();
    }
    // reduced motion: one frame, the carpet whole, kept on a canvas of its own (the site's policy
    // takes no data: picture); the context is let go at once
    if (o.reduced) {
      L.fade = 1; L.lit = 1; ph = 0.3; draw(3);
      const still = document.createElement("canvas");
      still.width = still.height = cv.width;
      still.getContext("2d")?.drawImage(cv, 0, 0);
      place(still);
      still.setAttribute("data-tile-still", "");
      host.appendChild(still);
      free();
    } else go();
    return {
      ready(r) {
        if (stopped) { r.page?.(); r.done?.(); return; }
        H = { at: performance.now(), ph, page: r.page, done: r.done, said: false };
        if (raf) cancelAnimationFrame(raf);
        raf = requestAnimationFrame(tick);
      },
      stop: free,
    };
  }

  /** A colour the theme paints, as WebGL's [r, g, b] in 0..1: the token resolved on `el`. */
  function rgb(el, token) {
    el.style.color = `var(${token})`;
    const v = getComputedStyle(el).color;
    el.style.color = "";
    const n = (v.match(/[\d.]+/g) ?? ["0", "0", "0"]).slice(0, 3).map(Number);
    return /^color\(/.test(v) ? n : n.map((x) => x / 255);
  }

  // ── the site's part: one tile a load, over the whole window ─────────────────────────────────
  const el = (tag, cls) => { const e = document.createElement(tag); e.className = cls; return e; };
  const cover = el("div", "mt-cover");
  cover.setAttribute("data-tile", "");
  cover.setAttribute("aria-hidden", "true");
  let settle;
  const tile = (globalThis.mengerTile = { shown: false, state: "idle", done: new Promise((r) => (settle = r)) });
  // idle → shown → leaving → done
  let built = false, face = false, lens = null, host = null, flat = null, reduced = false, wait = 0, raf = 0, timers = [];
  const later = (f, ms) => { const t = setTimeout(f, ms); timers.push(t); return t; };
  // (its own names: the page's script finds its parts by attribute, and this cover comes before them)
  const say = (s) => { tile.state = s; cover.dataset.tileState = s; };

  function finish() {
    if (tile.state === "done") return;
    clearTimeout(wait);
    for (const t of timers) clearTimeout(t);
    timers = [];
    if (raf) cancelAnimationFrame(raf);
    raf = 0;
    try { lens?.stop(); } catch { /* the cover goes all the same */ }
    lens = null;
    cover.remove();
    say("done");
    settle();
  }
  // Whatever goes wrong in here, the page is not left under the cover.
  const safe = (f) => (...a) => { try { return f(...a); } catch (e) { console.warn("tile:", e?.message ?? e); finish(); } };

  const step = safe(() => {
    if (tile.state === "idle") { if (built) finish(); } // built within 200 ms: never drawn, and its face is not waited for
    else if (tile.state === "shown" && built && face) leave();
  });

  // Shown only once loading has taken 200 ms: measured, then drawn.
  const show = safe(() => {
    wait = 0;
    if (built || tile.state !== "idle") return;
    reduced = globalThis.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false;
    say("shown");
    tile.shown = true;
    later(safe(() => { if (tile.state === "shown") leave(); }), LONGEST);
    const px = Math.round(Math.max(120, Math.min(PAGE[1], Math.min(innerWidth, innerHeight) * PAGE[0])));
    const stage = el("div", "mt-stage"), stack = el("div", "mt-stack"), word = el("div", "mt-word");
    host = el("div", "mt-host");
    host.style.setProperty("width", `${px}px`);
    host.style.setProperty("height", `${px}px`);
    word.textContent = "menger";
    stack.append(host, word);
    stage.append(stack);
    cover.append(stage);
    const colours = { bg: rgb(host, "--bg"), glass: rgb(host, "--tile-glass"), light: rgb(host, "--tile-light"), accent: rgb(host, "--accent") };
    const dark = 0.2126 * colours.bg[0] + 0.7152 * colours.bg[1] + 0.0722 * colours.bg[2] < 0.5;
    lens = descent(host, { px, reduced, dark, colours });
    cover.dataset.tileMode = lens ? "webgl" : "flat";
    if (lens) return;
    // no WebGL: the same window in lines, in a lens of CSS; still
    const NS = "http://www.w3.org/2000/svg", mk = (n, a) => { const e = document.createElementNS(NS, n); for (const k in a) e.setAttribute(k, a[k]); return e; };
    const svg = mk("svg", { viewBox: "0 0 .5 .5" }), g = mk("g", {});
    for (const h of FLAT) g.append(mk("rect", { x: h[0], y: h[1], width: h[2], height: h[2] }));
    svg.append(g, mk("circle", { class: "dot", cx: ".25", cy: ".25", r: ".008" }));
    flat = el("div", "mt-flat");
    flat.setAttribute("data-tile-flat", "");
    flat.append(svg);
    host.append(flat);
  });

  // The hand-off: reduced motion a plain cross-fade; else at rest, calmed, and the page opened from the lens.
  function leave() {
    say("leaving");
    cover.classList.add("leaving");
    if (document.hidden) { finish(); return; } // nobody is watching: the page is handed over at once
    if (reduced) { cover.classList.add("fading"); later(finish, 220); return; }
    later(finish, 4000); // a hand-off whose frames stop coming (the tab hidden half-way) still ends
    if (lens) lens.ready({ page: openPage, done: () => (lens = null) });
    else { flat?.classList.add("going"); later(openPage, 500); }
  }

  // The page shown through the lens, the opening growing from it until the page is whole.
  const openPage = safe(() => {
    if (tile.state !== "leaving" || !host) { finish(); return; }
    const cr = cover.getBoundingClientRect(), hr = host.getBoundingClientRect();
    const cx = hr.left + hr.width / 2 - cr.left, cy = hr.top + hr.height / 2 - cr.top;
    const r0 = hr.width / 2, R = Math.hypot(Math.max(cx, cr.width - cx), Math.max(cy, cr.height - cy));
    const at = performance.now();
    const frame = safe(() => {
      raf = 0;
      const u = Math.min(1, (performance.now() - at) / 1000 / WIDEN), r = r0 + (R - r0) * widen(u);
      const mask = `radial-gradient(circle at ${cx.toFixed(1)}px ${cy.toFixed(1)}px, transparent ${r.toFixed(1)}px, #000 ${(r + 1).toFixed(1)}px)`;
      cover.style.setProperty("-webkit-mask-image", mask);
      cover.style.setProperty("mask-image", mask);
      if (u >= 1) finish();
      else raf = requestAnimationFrame(frame);
    });
    frame();
  });

  try {
    // The page says it is built. Its script is deferred, so it has run, or failed, by the time the
    // document is parsed: a page not built by then (no script, one that would not load, one that
    // threw) has nothing more to wait for.
    const over = () => { if (!built) { built = true; face = true; step(); } };
    document.addEventListener("menger:built", () => { built = true; step(); });
    if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", over); else over();
    // The face the page's titles are set in, waited for only under a lens already drawn; one that fails is not.
    const got = () => { face = true; step(); };
    if (document.fonts?.load) document.fonts.load('1em "Archivo"').then(got, got); else face = true;
    // This is the first thing in the body: nothing of the page is drawn yet.
    document.body.append(cover);
    say("idle");
    wait = setTimeout(show, 200);
    step();
  } catch (e) {
    console.warn("tile:", e?.message ?? e);
    finish();
  }
})();

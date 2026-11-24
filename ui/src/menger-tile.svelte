<!-- The page indicator is a thin rule above the content while its section loads.
     It appears after 200 ms, clears on ready, and never intercepts input.
     A numbered size draws the original UI-20 descent lens for the component sheet.
     Both modes honour ready, sticky until topics, ondone and tile.done. -->
<script module>
  export const uses = [];

  /** The page's one WebGL context for tiles, shared by every bundle's copy of this module. */
  const LOCK = Symbol.for("menger.tile.webgl");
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
  export const FLAT = (() => {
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
   *  there is no WebGL here or another tile holds the page's one context. `o`: px, reduced, colours. */
  export function descent(host, o) {
    if (globalThis[LOCK]) return null;
    const px = o.px, dpr = Math.min(globalThis.devicePixelRatio || 1, 2), M = Math.round(px * 0.22), S = px + 2 * M;
    const cv = document.createElement("canvas");
    cv.width = cv.height = Math.round(S * dpr);
    cv.style.cssText = `position:absolute;left:${-M}px;top:${-M}px;width:${S}px;height:${S}px`;
    host.appendChild(cv);
    let gl = null;
    try { gl = cv.getContext("webgl", { antialias: false, alpha: false, depth: false, stencil: false, preserveDrawingBuffer: false }); } catch { gl = null; }
    if (!gl) { cv.remove(); return null; }
    const me = {};
    globalThis[LOCK] = me;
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
      console.warn("menger-tile: no lens in WebGL —", e?.message ?? e);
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
      if (globalThis[LOCK] === me) globalThis[LOCK] = null;
    }
    // reduced motion: one frame, the carpet whole, kept as an image; the context is let go at once
    if (o.reduced) {
      L.fade = 1; L.lit = 1; ph = 0.3; draw(3);
      const img = new Image();
      img.src = cv.toDataURL();
      img.style.cssText = cv.style.cssText;
      img.alt = "";
      img.setAttribute("data-tile-still", "");
      host.appendChild(img);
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
</script>

<script>
  import { onDestroy, tick as settled, untrack } from "svelte";
  import { bus } from "plexus-ui/host";

  let { size = "page", ready = null, until = null, ondone = null } = $props();
  const b = bus();

  // `until`: the sticky topics that say the part it covers is drawn, each heard once said (FRAME-53).
  const topics = untrack(() => (typeof until === "string" ? until.split(/[\s,]+/).filter(Boolean) : []));
  let heard = $state({});
  for (const t of topics) b.on(t, (d) => (heard = { ...heard, [t]: d ?? {} }), { last: true });
  const isReady = $derived(ready === true || ready === "true" || (ready == null && topics.length > 0 && topics.every((t) => heard[t] && heard[t].ready !== false)));

  const fixed = $derived(size !== "page" && Number(size) > 0 ? Math.round(Number(size)) : null);
  // idle → shown → leaving → done; a tile done is idle again when the part it covers waits again
  let phase = $state("idle");
  let mode = $state(null); // "webgl" | "flat", once shown
  let reduced = $state(false);
  let px = $state(0);
  let opening = $state(null); // the mask's circle, while the page opens out from the lens
  let cover = $state(null), host = $state(null);
  let lens = null, wait = 0, timers = [], raf = 0;
  // Handed off at LONGEST with the part still not ready: not shown again until that part has been ready once.
  let lifted = false;

  const later = (f, ms) => { const t = setTimeout(f, ms); timers.push(t); return t; };
  function clear() {
    clearTimeout(wait); wait = 0;
    for (const t of timers) clearTimeout(t);
    timers = [];
    if (raf) cancelAnimationFrame(raf);
    raf = 0;
    lens?.stop(); lens = null;
  }

  $effect(() => {
    const r = isReady;
    untrack(() => step(r));
  });

  function step(r) {
    if (r) lifted = false;
    if (phase === "idle") {
      if (r) { clearTimeout(wait); wait = 0; finish(); } // ready within 200 ms: never drawn
      else if (!wait && !lifted) wait = setTimeout(show, 200);
    } else if (phase === "shown") {
      if (r) leave();
    } else if (phase === "done" && !r && !lifted) {
      phase = "idle";
      wait = setTimeout(show, 200);
    }
  }

  // Shown only once loading has taken 200 ms: measured, then drawn.
  async function show() {
    wait = 0;
    if (isReady || phase !== "idle") return;
    reduced = globalThis.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false;
    phase = "shown";
    later(() => { if (phase === "shown" && !isReady) { lifted = true; leave(); } }, LONGEST);
    if (fixed == null) return;
    px = fixed;
    await settled();
    if (phase !== "shown" || !host) return;
    const colours = { bg: rgb(host, "--bg"), glass: rgb(host, "--tile-glass"), light: rgb(host, "--tile-light"), accent: rgb(host, "--accent") };
    const dark = 0.2126 * colours.bg[0] + 0.7152 * colours.bg[1] + 0.0722 * colours.bg[2] < 0.5;
    lens = descent(host, { px, reduced, dark, colours });
    mode = lens ? "webgl" : "flat";
  }

  // The hand-off: reduced motion a plain cross-fade; else at rest, calmed, and the page opened from the lens.
  function leave() {
    if (fixed == null) { finish(); return; }
    phase = "leaving";
    if (reduced) { later(finish, 220); return; }
    if (lens) lens.ready({ page: openPage, done: () => (lens = null) });
    else later(openPage, 500);
  }

  // The page shown through the lens, the opening growing from it until the page is whole.
  function openPage() {
    if (phase !== "leaving" || !cover || !host) { finish(); return; }
    const cr = cover.getBoundingClientRect(), hr = host.getBoundingClientRect();
    const cx = hr.left + hr.width / 2 - cr.left, cy = hr.top + hr.height / 2 - cr.top;
    const r0 = hr.width / 2, R = Math.hypot(Math.max(cx, cr.width - cx), Math.max(cy, cr.height - cy));
    const at = performance.now();
    const frame = () => {
      raf = 0;
      const u = Math.min(1, (performance.now() - at) / 1000 / WIDEN);
      opening = { x: cx, y: cy, r: r0 + (R - r0) * widen(u) };
      if (u >= 1) finish();
      else raf = requestAnimationFrame(frame);
    };
    frame();
  }

  function finish() {
    clear();
    phase = "done";
    mode = null;
    opening = null;
    ondone?.();
    b.emit("tile.done", {});
    if (!isReady) step(false);
  }

  onDestroy(clear);

  const mask = $derived(opening ? `radial-gradient(circle at ${opening.x.toFixed(1)}px ${opening.y.toFixed(1)}px, transparent ${opening.r.toFixed(1)}px, #000 ${(opening.r + 1).toFixed(1)}px)` : null);

</script>

<div class="mt" data-tile data-state={phase} data-mode={mode} data-size={fixed ?? "page"} aria-hidden={fixed ? "true" : undefined}
     style:width={fixed ? `${Math.round(fixed * 1.5)}px` : null} style:height={fixed ? `${Math.round(fixed * 1.5)}px` : null}>
  {#if fixed == null}
    {#if phase === "shown"}
      <div class="mt-progress" role="progressbar" aria-label="Loading page"></div>
    {/if}
  {:else if phase === "shown" || phase === "leaving"}
    <div class="mt-cover" class:leaving={phase === "leaving"} class:fading={phase === "leaving" && reduced} bind:this={cover}
         style:mask-image={mask}>
      <div class="mt-stage">
        <div class="mt-stack">
          <div class="mt-host" bind:this={host} style:width={`${px}px`} style:height={`${px}px`}>
            {#if mode === "flat"}
              <div class="flat" class:going={phase === "leaving" && !reduced} data-tile-flat>
                <svg viewBox="0 0 .5 .5"><g>{#each FLAT as h, i (i)}<rect x={h[0]} y={h[1]} width={h[2]} height={h[2]}/>{/each}</g><circle class="dot" cx=".25" cy=".25" r=".008"/></svg>
              </div>
            {/if}
          </div>
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  /* Over its offset parent (the section a page places it in); a numbered size stands on its own. */
  .mt { position: absolute; inset: 0; pointer-events: none; }
  .mt:not([data-size=page]) { position: relative; inset: auto; }
  .mt-cover { position: absolute; inset: 0 0 auto 0; height: 100%; background: var(--bg); pointer-events: auto; }
  .mt-cover.leaving { pointer-events: none; }
  .mt-cover.fading { opacity: 0; transition: opacity .2s linear; }
  .mt-stage { position: absolute; left: 0; right: 0; top: 0; height: 100%; display: grid; place-items: center; }
  .mt-stack { display: flex; flex-direction: column; align-items: center; gap: 22px; }
  .mt-host { position: relative; animation: mt-in .3s linear both; }
  .mt-progress { position: absolute; inset: 0 auto auto 0; width: min(56px, 20%); height: 2px; background: var(--accent); animation: mt-pulse 1s ease-in-out infinite alternate; }
  @keyframes mt-pulse { from { opacity: .4; } to { opacity: .85; } }

  /* No WebGL: the same window in lines, in a lens of CSS; still. The light falls off toward the rim. */
  .flat { position: absolute; inset: 0; overflow: hidden; border-radius: 50%; background: var(--tile-glass);
          box-shadow: inset 1.5px 1.5px 0 var(--tile-hi), inset -1px -1px 0 var(--tile-lo), 0 6px 16px var(--tile-drop); }
  .flat svg { position: absolute; inset: 0; width: 100%; height: 100%; }
  .flat rect { fill: none; stroke: var(--tile-stroke); stroke-width: 1.1px; vector-effect: non-scaling-stroke; }
  .flat .dot { fill: var(--accent); }
  .flat::after { content: ""; position: absolute; inset: 0; border-radius: 50%; background: radial-gradient(closest-side, transparent 50%, var(--tile-veil) 100%); }
  .flat.going { opacity: 0; transform: translateY(-8px); transition: opacity .4s ease .3s, transform .4s ease .3s; }

  @keyframes mt-in { from { opacity: 0; } to { opacity: 1; } }
  @media (prefers-reduced-motion: reduce) {
    .mt-host, .mt-progress { animation: none; }
  }
</style>

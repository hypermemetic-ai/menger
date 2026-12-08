// A managed child sends only the location of a gesture. Its parent decides
// which menu and actions are available. External embeds keep their own menu.
(function install() {
  if (parent === window) return;
  const key = Symbol.for("menger.frame-menu");
  const types = {ready:"menger:menu-ready", enable:"menger:menu-enable", open:"menger:menu-open", press:"menger:menu-press"};
  const scope = window[key] ||= {enabled:false};
  function post(type, data={}) { parent.postMessage({type,...data}, "*"); }
  function press(e) {
    if (scope.enabled && e.button===2 && !e.altKey && !e.shiftKey) post(types.press);
  }
  function relay(e) {
    if (!scope.enabled || e.altKey || (e.shiftKey && e.button===2)) return;
    const keyboard=e.button!==2, rect=e.target?.getBoundingClientRect?.();
    const x=keyboard && rect ? rect.left+4 : e.clientX, y=keyboard && rect ? rect.bottom : e.clientY;
    const overridden=e.defaultPrevented;
    e.preventDefault();
    e.stopImmediatePropagation();
    const comment=e.composedPath().find(node=>node?.matches?.("[data-comment-chat],[data-comment]"));
    const pin=comment?.dataset.commentChat || comment?.dataset.comment;
    post(types.open,{x,y,keyboard,overridden,pin});
  }
  function message(e) {
    if (!e.data || typeof e.data !== "object") return;
    if (e.source===parent) {
      if (e.data.type==="plexus:doc" && e.data.channel===location.hash.slice(1)) setTimeout(install,0);
      if (e.data.type==="menger:menu-probe") post(types.ready);
      if (e.data.type===types.enable) {
        scope.enabled=true;
        for (const child of document.querySelectorAll("iframe[data-menger-menu-peer]"))
          child.contentWindow?.postMessage({type:types.enable},"*");
      }
      return;
    }
    if (![types.ready,types.open,types.press].includes(e.data.type)) return;
    const child=[...document.querySelectorAll("iframe")].find(f=>f.contentWindow===e.source);
    if (!child || !(child.hasAttribute("srcdoc") || child.dataset.channel || child.closest("[data-frame-id]") || child.hasAttribute("data-menger-live"))) return;
    if (e.data.type===types.ready) {
      child.dataset.mengerMenuPeer="ready";
      if (scope.enabled) e.source.postMessage({type:types.enable},"*");
      return;
    }
    if (!scope.enabled || !child.hasAttribute("data-menger-menu-peer")) return;
    if (e.data.type===types.press) {post(types.press);return;}
    const {x,y,keyboard,overridden}=e.data;
    if (!Number.isFinite(x)||!Number.isFinite(y)||x<0||y<0||x>child.clientWidth||y>child.clientHeight) return;
    const r=child.getBoundingClientRect();
    if (!child.offsetWidth || !child.offsetHeight) return;
    post(types.open,{x:r.left+(child.clientLeft+x)*r.width/child.offsetWidth,
      y:r.top+(child.clientTop+y)*r.height/child.offsetHeight,keyboard:keyboard===true,overridden:overridden===true});
  }
  // Raw pages replace their document. Reinstall on the new document as well.
  if (scope.doc===document && scope.root===document.documentElement) return;
  if (scope.off) scope.off();
  scope.doc=document;scope.root=document.documentElement;
  window.addEventListener("pointerdown",press,true);
  window.addEventListener("contextmenu",relay,true);
  window.addEventListener("message",message);
  scope.off=()=>{window.removeEventListener("pointerdown",press,true);window.removeEventListener("contextmenu",relay,true);window.removeEventListener("message",message);};
  post(types.ready);
})();

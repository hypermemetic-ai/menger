// APP-122. Real, signed-in pages in two browser sessions. The geometry checks
// project the persisted polylines and SVG clips back through the browser's CTM.
import { browserSession, devPrincipal } from "../../scripts/throwaway-login.mjs";
import { push, sentCalls } from "../../scripts/ui-throwaway.mjs";
import { execFileSync } from "node:child_process";
import http from "node:http";
import { phoneCanvas } from "./support/live-canvas-phone.mjs";

export default async function(ctx) {
  const {test,assert,eventually,sy,openPage,server,fs,path,session}=ctx;
  const body = "# Mobile layout review\n\nUse the live pages beside this note to review the phone navigation.\n\n" +
    Array.from({length:35},(_,i)=>"## "+(i+1)+". "+["Queue navigation","Question rows","Bottom menu","Page spacing"][i%4]+"\n\nCompare the touch targets and the space around the current selection.").join("\n\n");
  const cell=(route="#/queue",x=26,y=96,id="phone")=>({id,route,x,y,w:390,h:844});
  const desk=frames=>({frames});
  const initialZoom=new Map();
  const make=(frames=[],zoom=1)=>{
    const id=sy("notes","create","--title","Mobile layout review","--body",body).find(e=>e.note).note.id;
    patch(id,{"menger.canvas":desk(frames)});
    if (zoom!==1) initialZoom.set(id,zoom);
    return id;
  };
  function patch(id, patch) {
    const file=path.join(path.dirname(session),"canvas-patch.json");
    fs.writeFileSync(file,JSON.stringify(patch));
    const result=sy("notes","props","--id",id,"--patch","@"+file);
    assert(result.some(e=>e.slot),"write canvas fixture: "+(result[0]?.message??"no slot"));
  }
  const props=id=>sy("notes","slot","--id",id).find(e=>e.slot).slot.props;
  const keys=id=>Object.keys(props(id)).filter(k=>k.startsWith("menger.ink."));
  const viewport="[data-canvas-view]", layer="[data-ink-layer]", col='[data-col="note"]';
  const frame=(p,id="phone")=>p.frameLocator('[data-frame-id="'+id+'"] iframe');
  // A page takes no input until it is clicked: the click that takes it lands on its cover.
  const take=async(p,id="phone")=>{
    await p.locator('[data-frame-id="'+id+'"] [data-frame-cover]').click({position:{x:40,y:300}});
    await p.locator('[data-frame-id="'+id+'"][data-active]').waitFor();
  };
  const bounds=(p,s)=>p.locator(s).boundingBox();
  // APP-129: a pin is one size; its whole words, what it is on, its responses and its buttons are in the chat a press on it opens.
  const inChat=async(p,pin)=>{
    const chat=p.locator('[data-comment-chat="'+await pin.getAttribute("data-comment")+'"]');
    if(!await chat.count()) await pin.click();
    await chat.waitFor();
    return chat;
  };
  // APP-123: on a phone a closed queue row holds no button; its actions are in the opened row. The row is
  // opened in the page in use, and a press on the empty desk gives the page back its cover.
  const openRow=async(p,id="phone")=>{
    const row=frame(p,id).locator('[data-id="'+ticket+'"]');
    await row.waitFor();
    await take(p,id);
    await row.locator('[data-action="open"]').click();
    await frame(p,id).locator('[data-id="'+ticket+'"][data-open="true"] [data-action="tickets.snooze"]').waitFor();
    const d=await bounds(p,viewport);
    await p.mouse.click(Math.round(d.x+d.width-20),Math.round(d.y+d.height-20));
    await p.locator('[data-frame-id="'+id+'"] [data-frame-cover]').waitFor();
  };
  const confirmContent = p => p.locator("[data-confirm-content] [data-confirm]").click();
  const near=(a,b,what,tol=.5)=>assert(Math.abs(a-b)<=tol,what+": "+a+" vs "+b);
  // What a press brings in rises into place (motion-watch: 6 px over .48 s). Its place is measured once it is there.
  const still=async l=>{await l.evaluate(el=>Promise.all(el.getAnimations().map(a=>a.finished)).then(()=>null)); return l;};
  async function opened(id,as) {
    const doc=await openPage("#/note/"+id,{signedIn:true,as});
    if(initialZoom.has(id)) {
      await doc.page.evaluate(([id,zoom])=>localStorage.setItem("menger.livePages.view."+id,JSON.stringify({x:0,y:0,zoom})),[id,initialZoom.get(id)]);
      await doc.page.reload();
    }
    await doc.page.setViewportSize({width:1440,height:960});
    await doc.page.locator(viewport).waitFor();
    await doc.page.locator('[data-ink-surface="canvas"]').waitFor({state:"attached"});
    return doc;
  }
  async function visit(id,fn,as) {
    const {page,context}=await opened(id,as);
    try {await fn(page);} finally {await context.close();}
  }
  async function drag(p,x,y,dx,dy) {
    await p.mouse.move(x,y); await p.mouse.down();
    await p.mouse.move(x+dx,y+dy,{steps:12}); await p.mouse.up();
  }
  async function pan(p) {
    const b=await bounds(p,viewport);
    await drag(p,b.x+16,b.y+b.height-22,200,0);
  }
  async function zoom(p,x,y,delta) {
    await p.mouse.move(x,y); await p.keyboard.down("Control");
    await p.mouse.wheel(0,delta); await p.keyboard.up("Control");
  }
  const marker=p=>p.getByRole("button",{name:/^Marker/});
  async function draw(p,pts) {
    await p.mouse.move(...pts[0]); await p.mouse.down();
    for(const pt of pts.slice(1)) await p.mouse.move(...pt);
    await p.mouse.up();
  }

  const epic="CANVAS";
  const ticket=sy("tickets","create","--epic",epic,"--kind","scope","--title","Review phone navigation").find(e=>e.ticket).ticket.id;
  sy("tickets","queue","--id",ticket,"--urgency","now","--reason","Check the bottom menu");
  // The second reader of the two-reader cases, an editor everywhere.
  sy("members","grant","--principal",devPrincipal("canvas-reader"),"--role","editor","--scope","*");

  await test("a_page_takes_no_input_until_it_is_clicked",async()=>{
    const id=make([cell()]);
    await visit(id,async p=>{
      const f=frame(p), row=f.locator('[data-id="'+ticket+'"]');
      await row.waitFor();
      const art='[data-frame-id="phone"]', cover=art+" [data-frame-cover]";
      await p.locator(cover).waitFor();
      const at=async()=>await bounds(p,art), scrolled=()=>f.locator("body").evaluate(el=>el.ownerDocument.defaultView.scrollY+(el.ownerDocument.scrollingElement?.scrollTop??0));
      const page0=await scrolled(), a0=await at(), c=await bounds(p,cover);
      // The wheel over a page that is not in use moves the desk, not the page.
      await p.mouse.move(c.x+c.width/2,c.y+200); await p.mouse.wheel(0,120);
      await eventually("the wheel over a covered page pans the desk",async()=>Math.abs((await at()).y-(a0.y-120))<1);
      assert(await scrolled()===page0,"the covered page did not scroll");
      assert(await p.locator(art+"[data-active]").count()===0,"the wheel took no page");
      // A drag over it moves the desk too, and is not the click that takes it.
      const a1=await at(), c1=await bounds(p,cover);
      await drag(p,c1.x+c1.width/2,c1.y+200,60,0);
      await eventually("a drag over a covered page pans the desk",async()=>Math.abs((await at()).x-(a1.x+60))<1);
      assert(await p.locator(art+"[data-active]").count()===0 && await p.locator(cover).count()===1,"a drag took no page");
      const hash=()=>p.locator(art+" iframe").evaluate(e=>e.contentWindow.location.hash);
      assert(await hash()==="#/queue","nothing in the page was pressed");
      // A click takes it: no cover, the focus inside, and a press in it reaches the page.
      await take(p);
      assert(await p.locator(cover).count()===0,"the page in use has no cover");
      await eventually("the focus is in the page in use",()=>p.evaluate(()=>document.activeElement?.tagName==="IFRAME"));
      await row.locator("a").first().click();
      await eventually("a press in the page in use reaches the page",async()=>await hash()!=="#/queue");
      // A press on the desk releases it, and the keys are the note's page's again.
      const v=await bounds(p,viewport);
      await p.mouse.click(v.x+v.width-12,v.y+v.height-12);
      await p.locator(cover).waitFor();
      assert(await p.locator(art+"[data-active]").count()===0,"a press on the desk releases the page");
      await eventually("the focus left the page",()=>p.evaluate(()=>document.activeElement?.tagName!=="IFRAME"));
      await p.keyboard.press("m");
      await eventually("M reaches the marker after the release",async()=>await p.locator(layer).getAttribute("data-active")==="true");
    });
  });
  await test("right_click_keeps_the_canvas_comment_at_its_original_spot_after_scrolling", async () => {
    const id = make([cell()]);
    await visit(id, async p => {
      const action = p.locator("[data-ticket-menu] [data-menu-item=comment]");
      const article = p.locator('[data-frame-id="phone"]');
      await frame(p).locator('[data-id="'+ticket+'"]').waitFor();
      // Through the active iframe, the point belongs to the page in its own pixels.
      await take(p);
      const glass = await article.locator("iframe").boundingBox();
      await p.mouse.click(glass.x + 100, glass.y + 200, {button:"right"});
      await action.click();
      const pageDraft = article.locator("[data-comment-draft] textarea");
      await pageDraft.fill("Frame review");
      await pageDraft.evaluate(el=>el.dispatchEvent(new KeyboardEvent("keydown",{key:"Enter",isComposing:true,bubbles:true,cancelable:true})));
      assert(await pageDraft.inputValue()==="Frame review","IME Enter does not pin composing text");
      const controls=article.locator("[data-comment-draft] [data-comment-composer]");
      assert(await controls.evaluate(el=>{
        const a=el.querySelector("[data-chat-file]").getBoundingClientRect(), b=el.querySelector("[data-comment-post]").getBoundingClientRect();
        return Math.abs((a.top+a.bottom)-(b.top+b.bottom))<4;
      }),"the canvas's attachment and Post controls share a row");
      await pageDraft.evaluate(field=>{
        const files=new DataTransfer();
        const png=Uint8Array.from(atob("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg=="),c=>c.charCodeAt(0));
        files.items.add(new File([png],"first.png",{type:"image/png"}));
        field.dispatchEvent(new ClipboardEvent("paste",{clipboardData:files,bubbles:true,cancelable:true}));
      });
      await eventually("the first comment accepts a clipboard image, previewed above the field",async()=>await controls.locator("[data-comment-attached]").count()===1);
      assert(await pageDraft.inputValue()==="Frame review","the field keeps the words alone; the media: link is not shown");
      await pageDraft.press("Enter");
      await eventually("the frame comment kept the page it was on", () =>
        Object.values(props(id)).some(c => c?.text?.startsWith("Frame review\n\n![first](media:") && c.frame === "phone"
          && Math.abs(c.x-100) <= 1 && Math.abs(c.y-200) <= 1 && c.el?.route === "#/queue"));

      const desk = await bounds(p,viewport);
      const x = Math.min(640, desk.width-140), y = 420;
      await p.mouse.click(desk.x+x, desk.y+y, {button:"right"});
      await action.waitFor();
      const world = p.locator("[data-canvas-world]");
      const before = await world.boundingBox();
      await p.mouse.move(desk.x+8, desk.y+desk.height-8);
      await p.mouse.wheel(0, 80);
      await eventually("the wheel panned the desk behind the menu", async () => (await world.boundingBox()).y < before.y-50);
      await action.click();
      const deskDraft = world.locator(":scope > [data-comment-draft] textarea");
      await deskDraft.fill("Desk review");
      await world.locator(":scope > [data-comment-draft] [data-comment-post]").click();
      await eventually("the desk comment kept its location before the pan", () =>
        Object.values(props(id)).some(c => c?.text === "Desk review" && c.frame === null &&
          Math.abs(c.x-(desk.x+x-before.x)) <= 1 && Math.abs(c.y-(desk.y+y-before.y)) <= 1));
      assert(await p.locator(viewport+"[data-commenting]").count() === 0, "a menu comment is a single pin");
    });
  });

  await test("a_comment_is_pinned_to_its_place_on_a_page_or_the_desk_and_reaches_another_reader",async()=>{
    const id=make([cell()]);
    const kept=()=>Object.entries(props(id)).filter(([k,v])=>k.startsWith("menger.comment.")&&v&&typeof v.text==="string").map(([,v])=>v);
    await visit(id,async p=>{
      const other=await opened(id,"canvas-reader");
      try {
        const art='[data-frame-id="phone"]', cover=art+" [data-frame-cover]", toggle=p.getByRole("button",{name:/^Comment/});
        await frame(p).locator('[data-id="'+ticket+'"]').waitFor();
        await p.locator(cover).waitFor();
        assert(await toggle.getAttribute("aria-pressed")==="false","Comment starts off");
        await toggle.click();
        await p.locator(viewport+"[data-commenting]").waitFor();
        // On a page: the click opens a composer at that place and does not take the page.
        const c=await bounds(p,cover);
        await p.mouse.click(c.x+100,c.y+200);
        const box=p.locator(art+" [data-comment-draft] textarea");
        await box.waitFor();
        assert(await p.locator(art+"[data-active]").count()===0,"a click with Comment on takes no page");
        await eventually("the composer has the focus",()=>box.evaluate(el=>el.ownerDocument.activeElement===el));
        await p.keyboard.type("The tab bar hides this row");
        await p.keyboard.press("Enter");
        const pin=p.locator(art+" [data-comment]");
        await pin.waitFor();
        assert((await pin.textContent()).includes("The tab bar hides this row"),"the pin shows its words");
        assert(await p.locator("[data-comment-draft]").count()===0,"the composer is gone once the comment is kept");
        await eventually("kept in the note's slot, in the page's own pixels",()=>{const [k]=kept(); return !!k&&k.frame==="phone"&&Math.abs(k.x-100)<=1&&Math.abs(k.y-200)<=1;});
        // Against the page as it stands now: the note's page may have moved since the press.
        const at=await (await still(pin)).boundingBox(), cNow=await bounds(p,cover);
        near(at.x-cNow.x,100,"the pin's corner is where the press was, across",1); near(at.y-cNow.y,200,"the pin's corner is where the press was, down",1);
        // It is kept with the element it is on: its tag, a path that finds it, the page's route, its box.
        const [first]=kept();
        assert(first.el&&typeof first.el.tag==="string"&&typeof first.el.path==="string"&&first.el.route==="#/queue","the comment names its element: "+JSON.stringify(first));
        assert(Array.isArray(first.box)&&first.box[0]<=100&&first.box[1]<=200&&first.box[0]+first.box[2]>=100&&first.box[1]+first.box[3]>=200,"the element's box holds the press: "+JSON.stringify(first.box));
        const el=frame(p).locator(first.el.path);
        assert(await el.count()===1&&await el.evaluate((n,tag)=>n.localName===tag,first.el.tag),"the path finds that element again");
        // Its outline is the element's box; an element that is most of its page has none.
        const elBox=await el.boundingBox(), ring=p.locator(art+" [data-comment-target]");
        if (elBox.width*elBox.height>=.7*390*844) assert(await ring.count()===0,"an element that is most of its page is not outlined");
        else { const outline=await (await still(ring)).boundingBox(); for (const side of ["x","y","width","height"]) near(outline[side],elBox[side],"the outline is the element's box, "+side,1.5); }
        assert((await (await inChat(p,pin)).locator("[data-comment-on]").textContent()).includes("on "+first.el.tag),"the opened comment says what it is on");
        await p.keyboard.press("Escape");
        await eventually("Escape closes the chat",async()=>await p.locator("[data-comment-chat]").count()===0);
        // The other reader gets it, on the same page at the same place.
        const theirs=other.page.locator(art+" [data-comment]");
        await theirs.waitFor();
        const oc=await bounds(other.page,cover), oat=await (await still(theirs)).boundingBox();
        near(oat.x-oc.x,100,"the other reader's pin, across",2); near(oat.y-oc.y,200,"the other reader's pin, down",2);
        // It moves with its page.
        const h=await bounds(p,art+" header");
        await drag(p,h.x+20,h.y+8,40,30);
        let seen;
        await eventually("the pin moved with its page",async()=>{
          const pinNow=await pin.boundingBox(), page=await bounds(p,art), glass=await bounds(p,cover);
          seen={pin:pinNow,page,glass,was:{pin:at,header:h}};
          return Math.abs(page.x-h.x-40)<1&&Math.abs(page.y-h.y-30)<1&&Math.abs(pinNow.x-glass.x-100)<=1&&Math.abs(pinNow.y-glass.y-200)<=1;
        }).catch(e=>{throw Error(e.message+": "+JSON.stringify(seen));});
        // Escape drops a draft and keeps nothing.
        const c2=await bounds(p,cover);
        await p.mouse.click(c2.x+200,c2.y+400);
        await box.waitFor();
        await p.keyboard.type("not this");
        await p.keyboard.press("Escape");
        await eventually("Escape drops the draft",async()=>await p.locator("[data-comment-draft]").count()===0);
        assert(kept().length===1,"a dropped draft keeps nothing");
        assert(await p.locator(viewport+"[data-commenting]").count()===1,"Escape in the composer leaves Comment on");
        // On the empty desk: kept with no page, in the desk's pixels, and drawn where the press was. Near the desk's
        // right edge the field and the pin are drawn to the left of the press, so that all of them is on the desk.
        const v=await bounds(p,viewport), dx=v.x+Math.min(640,v.width-140), dy=v.y+420;
        await p.mouse.click(dx,dy);
        const deskBox=p.locator("[data-canvas-world] > [data-comment-draft] textarea");
        await deskBox.waitFor();
        const field=await deskBox.boundingBox();
        assert(field.x>=v.x&&field.x+field.width<=v.x+v.width,"the field near the right edge is all on the desk: "+JSON.stringify({field,v}));
        await p.keyboard.type("Room for a tablet frame here");
        await p.keyboard.press("Enter");
        const deskPin=p.locator("[data-canvas-world] > [data-comment]");
        await deskPin.waitFor();
        await eventually("the desk's comment names no page",()=>kept().some(k=>k.frame===null&&k.text==="Room for a tablet frame here"));
        const dat=await (await still(deskPin)).boundingBox();
        const vNow=await bounds(p,viewport);
        // Typing in a field near the desk's edge never scrolls the desk inside its own box.
        assert((await p.locator(viewport).evaluate(el=>[el.scrollLeft,el.scrollTop])).every(v=>v===0),"the desk is never scrolled");
        near(dat.x+dat.width-vNow.x,dx-v.x,"the desk's pin ends where the press was, across",1); near(dat.y-vNow.y,dy-v.y,"the desk's pin is where the press was, down",1);
        assert(dat.x>=vNow.x&&dat.x+dat.width<=vNow.x+vNow.width,"a pin near the right edge is all on the desk");
        assert(kept().find(k=>k.frame===null).el===undefined,"a comment on the desk names no element");
        await other.page.locator("[data-canvas-world] > [data-comment]").waitFor();
        // Comment off: a click on the page takes it again, and comments nothing.
        await toggle.click();
        await eventually("Comment is off",async()=>await p.locator(viewport+"[data-commenting]").count()===0);
        await take(p);
        assert(await p.locator("[data-comment-draft]").count()===0 && kept().length===2,"with Comment off a click comments nothing");
        const v2=await bounds(p,viewport);
        await p.mouse.click(v2.x+v2.width-12,v2.y+v2.height-12);
        await p.locator(cover).waitFor();
        // Both are there after a reload.
        await p.reload();
        await p.locator(art+" [data-comment]").waitFor();
        await p.locator("[data-canvas-world] > [data-comment]").waitFor();
        // A comment whose page is removed is kept, and says so.
        await p.locator(art).getByLabel("Remove frame").click();
        await confirmContent(p);
        await eventually("the page's comment is drawn on the desk and says its page was removed",async()=>{
          const pins=p.locator("[data-canvas-world] > [data-comment]");
          return await pins.count()===2&&await pins.filter({hasText:"The tab bar hides this row"}).getAttribute("data-lost")==="";
        });
        assert((await (await inChat(p,p.locator("[data-canvas-world] > [data-comment]",{hasText:"The tab bar hides this row"}))).locator("[data-comment-lost]").textContent()).includes("its page was removed"),"opened, it says its page was removed");
        await p.keyboard.press("Escape");
        await eventually("Escape closes the chat",async()=>await p.locator("[data-comment-chat]").count()===0);
        // Deleting one takes it from the slot and from the other reader.
        await (await inChat(p,p.locator("[data-canvas-world] > [data-comment]",{hasText:"Room for a tablet frame here"}))).getByLabel("Delete comment").click();
        await confirmContent(p);
        await eventually("the deleted comment left the slot",()=>kept().length===1&&kept()[0].text==="The tab bar hides this row");
        await eventually("and the other reader's desk",async()=>await other.page.locator("[data-comment]",{hasText:"Room for a tablet frame here"}).count()===0);
      } finally { await other.context.close(); }
    });
  });

  // Owner, 2026-12-04: "we should be building layers. if a commend comes after a mark it should be on top";
  // "attach comments to the ui; I circle an element then put a comment on it; it should select the biggest
  // element that spans the marking I made".
  await test("a_comment_on_a_marking_takes_the_biggest_element_in_it_and_lies_in_the_order_it_was_made",async()=>{
    const id=make([cell()]);
    const kept=()=>Object.entries(props(id)).filter(([k,v])=>k.startsWith("menger.comment.")&&v&&typeof v.text==="string").map(([k,v])=>({...v,id:k.slice("menger.comment.".length)}));
    await visit(id,async p=>{
      const art='[data-frame-id="phone"]', cover=art+" [data-frame-cover]", toggle=p.getByRole("button",{name:/^Comment/});
      const button=frame(p).locator('[data-id="'+ticket+'"] [data-action="tickets.snooze"]');
      await openRow(p); await p.locator(cover).waitFor();
      const e=await (await still(button)).boundingBox();
      // A loop round the button as a hand draws it: a little outside it, all the way round.
      const cx=Math.round(e.x+e.width/2), cy=Math.round(e.y+e.height/2), rx=Math.round(e.width/2)+7, ry=Math.round(e.height/2)+7;
      const loop=Array.from({length:41},(_,i)=>[Math.round(cx+rx*Math.cos(i*Math.PI/20)),Math.round(cy+ry*Math.sin(i*Math.PI/20))]);
      await marker(p).click();
      await draw(p,loop);
      await eventually("the loop is kept",()=>keys(id).length===1);
      const stroke=keys(id)[0];
      assert(/^menger\.ink\.t[0-9a-z]{9}[0-9a-f]{10}$/.test(stroke),"a stroke's id begins with the time it was made: "+stroke);
      // The Live pages bar is pressed through the marker, and one tool is open at a time.
      await toggle.click();
      await eventually("Comment is on and the marker is off",async()=>await p.locator(viewport+"[data-commenting]").count()===1&&await p.locator(layer).getAttribute("data-active")==="false");
      // A press inside the loop: the field opens there and the button is outlined before a word is typed.
      await p.mouse.click(cx,cy);
      await p.locator(art+" [data-comment-draft] textarea").waitFor();
      const chosen=await (await still(p.locator(art+' [data-comment-target="draft"]'))).boundingBox();
      for (const side of ["x","y","width","height"]) near(chosen[side],e[side],"the outline while writing is the button's box, "+side,1.5);
      await p.keyboard.type("Move this");
      await p.keyboard.press("Enter");
      await eventually("kept with its element",()=>!!kept()[0]?.el);
      const [k]=kept();
      assert(k.el.tag==="button"&&k.el.attrs?.["data-action"]==="tickets.snooze","the biggest element in the loop is the button, not a part of it nor its row: "+JSON.stringify(k.el));
      assert(k.el.route==="#/queue"&&k.el.in.length>0&&typeof k.el.text==="string","the record names the route, the components it is in and its words: "+JSON.stringify(k.el));
      assert(k.mark===stroke.slice("menger.ink.".length),"the comment names the marking it was put on");
      const again=frame(p).locator(k.el.path);
      assert(await again.count()===1&&await again.evaluate(n=>n.dataset.action==="tickets.snooze"),"the path finds the button again: "+k.el.path);
      const pin=p.locator(art+' [data-comment="'+k.id+'"]'), outline=p.locator(art+' [data-comment-target="'+k.id+'"]');
      await pin.waitFor();
      const o=await (await still(outline)).boundingBox();
      for (const side of ["x","y","width","height"]) near(o[side],e[side],"the outline is the button's box, "+side,1.5);
      // Layers. What the browser draws on top at a point, the newest first: the pin, or a stroke's key.
      const stack=(x,y)=>p.evaluate(([x,y])=>{
        const lines=[...document.querySelectorAll("polyline[data-ink]")];
        for (const l of lines) l.style.pointerEvents="visibleStroke";
        try { return document.elementsFromPoint(x,y).map(el=>el.closest("[data-comment]") ? "pin" : el.matches("polyline[data-ink]") ? el.dataset.ink : null).filter(Boolean).filter((v,i,a)=>a.indexOf(v)===i); }
        finally { for (const l of lines) l.style.removeProperty("pointer-events"); }
      },[x,y]);
      const pinBox=await (await still(pin)).boundingBox();
      assert(pinBox.width>rx+4&&pinBox.height>14,"the pin covers the loop's right side: "+JSON.stringify(pinBox));
      const under=await stack(cx+rx,cy+2);
      assert(under[0]==="pin"&&under.includes(stroke),"a comment made after a mark lies above it: "+JSON.stringify(under));
      // A mark made after the comment lies above the comment.
      await marker(p).click();
      await eventually("turning the marker on turns Comment off",async()=>await p.locator(viewport+"[data-commenting]").count()===0&&await p.locator(layer).getAttribute("data-active")==="true");
      await draw(p,[[cx+6,cy+8],[cx+20,cy+8],[cx+Math.min(60,Math.round(pinBox.width)-6),cy+8]]);
      await eventually("the second mark is kept",()=>keys(id).length===2);
      const second=keys(id).find(key=>key!==stroke);
      await eventually("a mark made after a comment lies above it",async()=>{const over=await stack(cx+20,cy+8); return over[0]===second&&over.includes("pin");});
      const steps=await p.evaluate(()=>({pin:Number(getComputedStyle(document.querySelector("[data-comment]")).zIndex),bands:[...document.querySelectorAll("[data-ink-band]")].map(b=>Number(getComputedStyle(b).zIndex))}));
      assert(steps.bands.length===2&&Math.min(...steps.bands)<steps.pin&&steps.pin<Math.max(...steps.bands),"mark, comment, mark: three steps of one stack: "+JSON.stringify(steps));
      await p.keyboard.press("Escape");
      await eventually("Escape leaves the marker",async()=>await p.locator(layer).getAttribute("data-active")==="false");
      // The comment follows its element: a wider page lays the queue out again and the button moves.
      await p.locator(art).getByLabel("Frame size").selectOption({label:"768×1024"});
      let seen;
      await eventually("the outline and the pin follow the button",async()=>{
        const b=await button.boundingBox(), o=await outline.boundingBox(), at=await pin.boundingBox();
        seen={b,o,at,was:{e,pinBox}};
        return !!b&&!!o&&(Math.abs(b.x-e.x)>4||Math.abs(b.y-e.y)>4||Math.abs(b.width-e.width)>4)&&["x","y","width","height"].every(side=>Math.abs(o[side]-b[side])<=1.5)&&
          // as far from the button as it was put: by its left edge, or by its right where it is drawn to the left of its place
          (Math.abs((at.x-b.x)-(pinBox.x-e.x))<=1.5||Math.abs((at.x+at.width-b.x)-(pinBox.x-e.x))<=1.5)&&Math.abs((at.y-b.y)-(pinBox.y-e.y))<=1.5;
      }).catch(err=>{throw Error(err.message+": "+JSON.stringify(seen));});
      // Its element gone from the page: the pin stays where it was put and says so.
      await p.locator(art+" [data-frame-cover]").click({position:{x:40,y:500}});
      await frame(p).locator("body").evaluate(()=>{location.hash="#/board";});
      await eventually("on another route the comment says its element is not there",async()=>await pin.getAttribute("data-gone")===""&&await outline.count()===0);
      assert((await (await inChat(p,pin)).locator("[data-comment-on]").textContent()).includes("not on this page now"),"opened, the comment says its element is not on this page now");
    });
  });

  // Owner, 2026-12-04: "esc should exit an open tool".
  await test("escape_leaves_the_open_tool",async()=>{
    const id=make([cell()]);
    await visit(id,async p=>{
      const cover='[data-frame-id="phone"] [data-frame-cover]', toggle=p.getByRole("button",{name:/^Comment/});
      await p.locator(cover).waitFor();
      const commenting=async()=>await p.locator(viewport+"[data-commenting]").count()===1;
      const marking=async()=>await p.locator(layer).getAttribute("data-active")==="true";
      const draft=p.locator("[data-comment-draft] textarea");
      await toggle.click();
      assert(await commenting(),"Comment is on");
      await p.keyboard.press("Escape");
      await eventually("Escape leaves Comment",async()=>!await commenting()&&await toggle.getAttribute("aria-pressed")==="false");
      // An empty field: one Escape closes it and leaves Comment.
      await toggle.click();
      const c=await bounds(p,cover);
      await p.mouse.click(c.x+120,c.y+300);
      await draft.waitFor();
      await eventually("the field has the focus",()=>draft.evaluate(el=>el.ownerDocument.activeElement===el));
      await p.keyboard.press("Escape");
      await eventually("Escape in an empty field closes it and leaves Comment",async()=>await draft.count()===0&&!await commenting());
      // Words in the field: the first Escape drops them, the second leaves Comment.
      await toggle.click();
      await p.mouse.click(c.x+120,c.y+300);
      await draft.waitFor();
      await p.keyboard.type("not this");
      await p.keyboard.press("Escape");
      await eventually("Escape drops the words",async()=>await draft.count()===0);
      assert(await commenting(),"Comment is still on after the words are dropped");
      await p.keyboard.press("Escape");
      await eventually("the second Escape leaves Comment",async()=>!await commenting());
      assert(!Object.keys(props(id)).some(k=>k.startsWith("menger.comment.")),"nothing was kept");
      // The marker, from the button and from its key.
      await marker(p).click();
      assert(await marking(),"the marker is on");
      await p.keyboard.press("Escape");
      await eventually("Escape leaves the marker",async()=>!await marking());
      await p.keyboard.press("m");
      await eventually("M turns the marker on",marking);
      await p.keyboard.press("Escape");
      await eventually("Escape leaves the marker again",async()=>!await marking());
      // Escape with no tool open is the page's own: it does nothing here.
      await p.keyboard.press("Escape");
      assert(!await marking()&&!await commenting(),"no tool opens on Escape");
    });
  });

  // APP-129. Owner, 2026-12-04: "comments should not grow; then should be a certain size only"; "no side panel. it should
  // just expand into a mobile sized chat. if this canvas is being viewed inside a mobile device it expands into the full
  // window"; "comments should be able to render any element"; "I should be able to move the comment chat".
  const shots=process.env.CANVAS_SHOTS;
  const shot=async(p,name)=>{ if(shots){ await p.evaluate(()=>Promise.all(document.getAnimations().map(a=>a.finished.catch(()=>null))).then(()=>null)); fs.mkdirSync(shots,{recursive:true}); await p.screenshot({path:path.join(shots,ctx.browser.browserType().name()+"-"+name+".png")}); } };
  await phoneCanvas(ctx, {make, patch, props, cell, shot});
  const HASH="ab".repeat(32);
  const longWords="The bottom menu covers the last row of the queue when the list is longer than the screen. ".repeat(7).trim();
  const threadOf=(cid,at0)=>Object.fromEntries(Array.from({length:10},(_,i)=>["menger.reply."+cid+".r"+String(i).padStart(2,"0"),{text:"Response number "+(i+1)+" of ten, long enough to take a line or two in a chat as wide as a phone.",at:at0+1000*(i+1),...(i%2 ? {} : {by:"builder"})}]));
  await test("a_pin_is_one_size_and_opens_in_place_into_a_chat_that_is_moved_and_draws_what_a_body_draws",async()=>{
    const id=make([cell()]);
    const at0=Date.now()-3600000, A="aaaaaaaa-0001", B="bbbbbbbb-0002", C="cccccccc-0003";
    assert(longWords.length>=600,"600 characters");
    patch(id,{["menger.comment."+A]:{text:longWords,x:150,y:150,frame:null,at:at0},["menger.comment."+B]:{text:"**Three** words here",x:150,y:220,frame:null,at:at0+1},...threadOf(A,at0)});
    await visit(id,async p=>{
      const pin=k=>p.locator('[data-comment="'+k+'"]'), chat=k=>p.locator('[data-comment-chat="'+k+'"]'), any=p.locator("[data-comment-chat]");
      const art='[data-frame-id="phone"]';
      await pin(A).waitFor(); await pin(B).waitFor(); await p.locator(art+" [data-frame-cover]").waitFor();
      const d=await bounds(p,viewport);
      // One size: 600 characters and ten responses, or three words and none.
      const a=await (await still(pin(A))).boundingBox(), b=await (await still(pin(B))).boundingBox();
      near(a.width,176,"a pin's width"); near(a.height,28,"a pin's height"); near(b.width,a.width,"the two pins are as wide"); near(b.height,a.height,"and as tall");
      assert((await pin(A).locator("[data-reply-count]").textContent()).trim()==="10"&&await pin(B).locator("[data-reply-count]").count()===0,"the pin says 10, and the other counts nothing");
      assert((await pin(B).locator("[data-comment-words]").textContent())==="**Three** words here"&&await pin(B).locator("strong").count()===0,"the closed pin shows plain words");
      await shot(p,"desk-closed");
      // Opened on a desk: a phone's width, at the pin, inside the canvas; everything is there; nothing on the canvas moved.
      const pageWas=await bounds(p,art), propsWas=JSON.stringify(props(id));
      await pin(A).click();
      await chat(A).waitFor();await still(chat(A));
      assert(await chat(A).evaluate(el => !!el.closest('[data-component="comment-thread"]')), "the pin opens the shared thread through its bound mark");
      const inside=async()=>{const c=await any.boundingBox(); return c.x>=d.x-.5&&c.y>=d.y-.5&&c.x+c.width<=d.x+d.width+.5&&c.y+c.height<=d.y+d.height+.5 ? c : null;};
      let c;
      await eventually("the chat is wholly inside the canvas",async()=>!!(c=await inside()));
      near(c.width,390,"the chat is a phone's width",1); near(c.x,a.x,"it opens at its pin, across",1); near(c.y,a.y,"and down",1);
      assert(c.height>400&&c.height<=640.5,"and about a phone's height: "+c.height);
      assert((await chat(A).locator("[data-chat-words]").textContent()).trim()===longWords,"the whole words");
      assert(await chat(A).locator("[data-reply]").count()===10,"all ten responses");
      const talk=chat(A).locator("[data-chat-talk]");
      const lastSeen=async()=>{const t=await talk.boundingBox(), l=await chat(A).locator("[data-reply]").last().boundingBox(); return l.y>=t.y-1&&l.y+l.height<=t.y+t.height+1;};
      await eventually("the newest response is in view",lastSeen);
      assert(await talk.evaluate(t=>t.scrollHeight>t.clientHeight+50),"the list scrolls inside the chat");
      assert(await pin(A).getAttribute("data-open")===""&&await pin(A).getAttribute("aria-expanded")==="true","its pin is marked");
      const pageNow=await bounds(p,art);
      near(pageNow.x,pageWas.x,"no page moved, across"); near(pageNow.y,pageWas.y,"no page moved, down"); near((await pin(B).boundingBox()).y,b.y,"nor a pin");
      // Above everything: the browser's own hit test at its middle finds the chat.
      assert(await p.evaluate(([x,y])=>!!document.elementFromPoint(x,y)?.closest("[data-comment-chat]"),[c.x+c.width/2,c.y+c.height/2]),"the chat is on top at its middle");
      await shot(p,"desk-open");
      // The wheel over it scrolls its list and does not move the desk.
      await p.mouse.move(c.x+c.width/2,c.y+c.height/2); await p.mouse.wheel(0,-400);
      await eventually("the wheel scrolled the list",async()=>!await lastSeen());
      near((await bounds(p,art)).y,pageWas.y,"the desk did not move under the wheel");
      // A response written at its foot is added under them, and is in view.
      await chat(A).getByLabel("Respond").click();
      await p.keyboard.type("And an eleventh"); await p.keyboard.press("Enter");
      await eventually("the eleventh is under the ten",async()=>await chat(A).locator("[data-reply]").count()===11&&(await chat(A).locator("[data-reply-text]").last().textContent()).trim()==="And an eleventh"&&await lastSeen());
      assert((await pin(A).locator("[data-reply-count]").textContent()).trim()==="11","the pin counts eleven"); near((await pin(A).boundingBox()).width,a.width,"and is the size it was");
      // Raw HTML now follows a ticket body: script and handler run in its opaque frame only.
      const raw = ["Here is the **row**:", "![the row](media:"+HASH+")", "- one\n- two",
        "`code` and [a link](https://example.com/x)",
        '<button id="raw-click" onclick="document.body.dataset.clicked=1">Press</button>',
        '<script>window.__chatRaw=1;document.body.dataset.ran=1</script>',
        '<img src="/nothing.png" onerror="window.__chatHandler=2" onclick="window.__chatHandler=3">',
        '<a href="javascript:window.__chatHandler=4">press</a>'].join("\n\n");
      patch(id,{["menger.reply."+A+".zmd"]:{at:Date.now()+5,by:"builder",text:raw}});
      const md=chat(A).locator('[data-reply="zmd"]');
      const iframe=md.locator('[data-kind=body] iframe[data-buffer=shown]');
      await iframe.waitFor();
      const fr=iframe.contentFrame();
      await fr.locator("body[data-ran]").waitFor();
      await fr.locator("#raw-click").click();
      assert(await fr.locator("body").getAttribute("data-clicked")==="1","the handler ran in the same frame as the script");
      assert((await fr.locator("img").first().getAttribute("src")).endsWith("/media/"+HASH)&&await fr.locator("li").count()===2&&
        await fr.locator("strong").count()===1&&await fr.locator("code").count()===1&&await fr.locator("a").first().getAttribute("href")==="https://example.com/x",
        "the image, list, emphasis, code and link are in the raw body's frame");
      const sandbox=(await iframe.getAttribute("sandbox")).split(/\s+/);
      assert(sandbox.includes("allow-scripts")&&!sandbox.includes("allow-same-origin")&&
        await fr.locator("body").evaluate(el=>el.ownerDocument.defaultView.origin==="null"),"the frame has an opaque origin");
      assert(await p.evaluate(()=>window.__chatRaw===undefined&&window.__chatHandler===undefined&&!document.body.dataset.clicked&&!document.body.dataset.ran)&&
        await md.locator("script,[onclick],a[href^='javascript:'],#raw-click").count()===0,"the app has neither the frame's code nor its effects");
      assert(new URL(p.url()).hash==="#/note/"+id,"and the page is where it was");
      // Moved by its head, it stays where it was put while the canvas pans under it; its pin stays marked.
      const before=await any.boundingBox(), inkWas=keys(id).length, commentsWas=Object.keys(props(id)).filter(k=>k.startsWith("menger.comment.")).length;
      const propsBefore=JSON.stringify(props(id));
      const head=await chat(A).locator("[data-chat-head]").boundingBox();
      // (The scenario's 300 px does not fit this window's canvas beside a chat 390 wide: 130 left and 40 down do.)
      await drag(p,head.x+90,head.y+head.height/2,-130,40);
      let put=await any.boundingBox();
      near(put.x,before.x-130,"the chat is 130 px left of where it opened",1.5); near(put.y,before.y+40,"and 40 down",1.5);
      // Dragged further than the canvas reaches, it stops 8 px inside it.
      await drag(p,head.x-40,head.y+40+head.height/2,600,0);
      put=await any.boundingBox();
      near(put.x,d.x+d.width-before.width-8,"dragged past the edge, it is kept inside the canvas",1.5);
      near((await bounds(p,art)).x,pageWas.x,"the drag did not pan the desk");
      const pinBefore=await pin(A).boundingBox();
      // (Dragged from the desk's left margin: the app's notice that the made-up picture could not load lies over the desk's foot.)
      await drag(p,d.x+12,d.y+400,200,0);
      let pinAfter;
      await eventually("the canvas panned under it",async()=>Math.abs((pinAfter=await pin(A).boundingBox()).x-pinBefore.x-200)<=1).catch(e=>{throw Error(e.message+": "+JSON.stringify([pinBefore,pinAfter]));});
      const after=await any.boundingBox();
      near(after.x,put.x,"the chat stayed where it was put, across"); near(after.y,put.y,"and down");
      assert(await pin(A).getAttribute("data-open")==="","its pin is still marked");
      assert(keys(id).length===inkWas&&Object.keys(props(id)).filter(k=>k.startsWith("menger.comment.")).length===commentsWas&&JSON.stringify(props(id))===propsBefore,"the drag drew nothing, made no comment and wrote nothing to the note");
      assert(await p.evaluate(()=>String(getSelection())===""),"and selected no text");
      await shot(p,"desk-moved");
      // The canvas back where it was, so the second pin is clear of the chat.
      await drag(p,d.x+212,d.y+400,-200,0);
      await eventually("the canvas is back",async()=>Math.abs((await pin(A).boundingBox()).x-pinBefore.x)<=1);
      near((await any.boundingBox()).x,put.x,"and the chat is still where it was put");
      // Another pin: the chat shows that one, at that pin; its words are drawn as a body's.
      await pin(B).click();
      await chat(B).waitFor();
      await chat(A).waitFor({state:'detached'});
      await still(chat(B));
      assert(await any.count()===1&&await pin(A).getAttribute("data-open")===null&&await pin(B).getAttribute("data-open")==="","the chat shows the second comment");
      const secondWords=chat(B).locator("[data-chat-words]");
      await eventually("the rendered body replaces the plain preview",async()=>await secondWords.locator("strong").count()===1 && (await secondWords.textContent()).trim()==="Three words here");
      // Its close closes it (the chat lies over its own pin until it is moved).
      await chat(B).getByRole("button",{name:"Close comment"}).click();
      await eventually("its close closes it",async()=>await any.count()===0);
      // Escape closes the chat first; Comment, if it was on, is still on after the first Escape.
      const toggle=p.getByRole("button",{name:/^Comment/});
      await pin(A).click(); await chat(A).waitFor();
      await toggle.click();
      assert(await toggle.getAttribute("aria-pressed")==="true"&&await any.count()===1,"Comment on, the chat open");
      await p.keyboard.press("Escape");
      await eventually("the first Escape closes the chat and leaves Comment on",async()=>await any.count()===0&&await toggle.getAttribute("aria-pressed")==="true"&&await pin(A).getAttribute("data-open")===null);
      near((await pin(A).boundingBox()).width,a.width,"the pin is its one size");
      await p.keyboard.press("Escape");
      await eventually("the second leaves Comment",async()=>await toggle.getAttribute("aria-pressed")==="false");
      assert(new URL(p.url()).hash==="#/note/"+id,"still on the note");
      // A press on the empty desk closes it, and makes no comment of it.
      await pin(A).click(); await chat(A).waitFor();
      const open=await (await still(any)).boundingBox();
      await p.mouse.click(Math.round(open.x+open.width+40<d.x+d.width-10 ? open.x+open.width+40 : open.x-40),Math.round(d.y+d.height-14));
      await eventually("a press on the empty desk closes it",async()=>await any.count()===0);
      // Near the canvas's edge, the chat is moved in.
      const v=await p.evaluate(key=>JSON.parse(localStorage.getItem(key)),"menger.livePages.view."+id);
      patch(id,{["menger.comment."+C]:{text:"At the edge",x:Math.round((d.width-30-v.x)/v.zoom),y:Math.round((d.height-20-v.y)/v.zoom),frame:null,at:Date.now()}});
      await pin(C).waitFor();
      await pin(C).click({position:{x:8,y:8}}); await chat(C).waitFor();
      await eventually("opened at the edge, the chat is wholly inside the canvas",async()=>!!(await inside()));
      await shot(p,"desk-edge");
      await p.keyboard.press("Escape");
      // At another zoom a pin is the size it was.
      await zoom(p,d.x+d.width/2,d.y+d.height/2,240);
      await eventually("the canvas zoomed",async()=>(await p.evaluate(key=>JSON.parse(localStorage.getItem(key)).zoom,"menger.livePages.view."+id))!==v.zoom);
      let z;
      await eventually("zoomed, a pin is as wide as it was",async()=>Math.abs((z=await (await still(pin(A))).boundingBox()).width-a.width)<=1).catch(async e=>{throw Error(e.message+": "+JSON.stringify([z,await pin(A).evaluate(el=>[el.style.transform,getComputedStyle(el).transform,getComputedStyle(el.closest("[data-canvas-world]")).transform])]));});
      near(z.width,a.width,"zoomed, a pin is as wide",1); near(z.height,a.height,"and as tall",1);
    });
  });

  await test("a_named_canvas_draws_ticket_bodies_without_an_owning_ticket",async()=>{
    const id=make([cell()]), cid="body-01", now=Date.now();
    const reader="thread-viewer";
    sy("members","grant","--principal",devPrincipal(reader),"--role","viewer","--scope","*");
    const [fileInfo]=sy("media","put","--note",id,"--name","review.txt","--data",Buffer.from("Review notes").toString("base64"));
    assert(fileInfo.type==="stored","the chat fixture file is kept for the note");
    const opening=['<m-summary><m-answer>Ready for review</m-answer></m-summary>','',
      '| Field | Result |','| --- | --- |','| Layout | Ready |','','[Review notes](media:'+fileInfo.hash+')'].join('\n');
    const text=['<m-input><m-question>Which layout?</m-question><m-option>Wide</m-option></m-input>',
      '- [ ] Review '+ticket,'<m-details summary="Details">\nA folded answer.\n</m-details>',
      '```mermaid\nflowchart LR\n  A --> B\n```',
      `<m-mockup>\n<p id="fluid">Fluid preview</p><script>plexus.call("tickets.get",{id:${JSON.stringify(ticket)}}).then(r=>document.querySelector("#fluid").textContent=r.find(e=>e.ticket)?.ticket.title)</script>\n</m-mockup>`].join('\n\n');
    patch(id,{["menger.comment."+cid]:{text:opening,x:30,y:120,at:now},
      ["menger.reply."+cid+".body"]:{text,at:now+1,by:"builder"}});
    // The authored frame renderer and shared Markdown parser travel with the canvas.
    const file=path.join(path.dirname(session),"thread-sources.json");
    const sources=["comment-thread","live-canvas","note-marker","body-renderer","body-content","body-blocks","tag-source","m-page","m-mockup","m-live","ticket-links","question-card","message-artifact","image-viewer","confirm-content"].map(name=>({name,profile:"svelte/1",
      source:fs.readFileSync(new URL("../../ui/src/"+name+".svelte",import.meta.url),"utf8")}));
    fs.writeFileSync(file,JSON.stringify({bundle:"notes",sources}));
    const result=execFileSync("synapse",["--no-hold","--token-file",session,"-j","-p","@"+file,"-P",String(server.ws),"menger","ui","author"],
      {encoding:"utf8",env:{...process.env,XDG_CACHE_HOME:path.join(path.dirname(session),"cache")}});
    const version=result.trim().split("\n").map(line=>JSON.parse(line).content).find(e=>e?.type==="authored")?.version;
    assert(version,"author the named canvas and thread together: "+result.slice(-1500));
    const assigned=sy("ui","slots","set","--layout","editor-screen","--slot","live-canvas","--component","live-canvas","--version",version);
    assert(assigned.some(e=>e.type==="set"&&e.version===version),"the page places the authored canvas");
    try {
      await visit(id,async p=>{
        const pin=p.locator('[data-comment="'+cid+'"]');
        await pin.click();
        const chat=p.locator("[data-comment-chat]"), first=chat.locator("[data-chat-words]"), reply=chat.locator("[data-reply-text]");
        await first.locator("m-summary m-answer").waitFor();
        assert((await first.locator("td").allTextContents()).join(" ")==="Layout Ready","the opening has the house answer and the table");
        const placed=await first.locator('[data-component="media-draw"]').getAttribute("data-version");
        assert(placed===ctx.v2.version&&placed!==version,"the notes version uses the page's body renderer");
        await first.locator('[data-media="file"] a[download="review.txt"]').waitFor();
        const input=reply.locator("[data-input=q1]");
        assert(await input.locator("[data-field=question]").innerText()==="Which layout?" &&
          await input.getByRole("button",{name:"Wide"}).isDisabled(),"the viewer sees the choice disabled");
        await input.getByText(/editing access is required/i).waitFor();
        const task=reply.getByRole("checkbox",{name:"Review "+ticket});
        assert(await task.isDisabled() && await task.getAttribute("aria-checked")==="false","the ownerless task has a disabled, unchecked box");
        const reason=await task.getAttribute("aria-describedby");
        await reply.locator('[id="'+reason+'"]').filter({hasText:/no document to save to/}).waitFor();
        const at=(await sentCalls(p)).length;
        await task.click({force:true}); await task.focus(); await p.keyboard.press("Space");
        assert(await task.getAttribute("aria-checked")==="false" && !(await sentCalls(p)).slice(at).some(c=>/^(notes.props|tickets.amend)$/.test(c.method)),"the disabled box neither ticks nor writes");
        assert((await reply.innerText()).includes(ticket) && await reply.locator("a[data-pill]").count()===0,"the ticket ID stays literal without a lookup");

        await reply.getByText("Details",{exact:true}).click();
        await reply.getByText("A folded answer.").waitFor();
        await reply.locator('[data-surface=mermaid-diagram][data-state=drawn] svg').waitFor();
        const iframe=reply.locator('[data-kind=page] iframe[data-buffer=shown]');
        await iframe.contentFrame().getByText("Review phone navigation",{exact:true}).waitFor();
        const fits=async()=>near((await iframe.boundingBox()).width,(await reply.boundingBox()).width,"a fluid mockup fills the message",3);
        await fits();
        await chat.getByRole("button",{name:"Fill canvas"}).click();
        await eventually("the same frame grows with the message",async()=>Math.abs((await iframe.boundingBox()).width-(await reply.boundingBox()).width)<3);
      },reader);
    } finally { sy("ui","slots","clear","--layout","editor-screen","--slot","live-canvas"); }
  });

  const choiceQuestion='<m-input><m-question>Ship the sidebars now?</m-question><m-option recommended>Yes</m-option><m-option>Wait</m-option></m-input>';
  const multiQuestion='<m-input id="surfaces" kind="multi">\n<m-question>Which surfaces?</m-question>\n<m-choice value="desk">Desktop</m-choice>\n<m-choice value="phone">Phone</m-choice>\n</m-input>';
  const textQuestion='<m-input kind="text"><m-question>What should change?</m-question></m-input>';
  async function questionShot(locator,name) {
    if (!shots) return;
    fs.mkdirSync(shots,{recursive:true});
    await locator.evaluate(el=>Promise.all(el.ownerDocument.getAnimations().map(a=>a.finished.catch(()=>null))));
    await locator.screenshot({path:path.join(shots,"question-"+name+".png")});
  }

  await test("thread_questions_use_ticket_controls_and_watch_undoable_note_answers",async()=>{
    const id=make([cell()]), cid="review", at=Date.now();
    patch(id,{["menger.comment."+cid]:{text:choiceQuestion,x:25,y:90,by:"builder",at},
      ["menger.reply."+cid+".checks"]:{text:["```html\n"+choiceQuestion+"\n```",multiQuestion,textQuestion].join("\n\n"),by:"builder",at:at+1}});
    const viewer="question-viewer";
    sy("members","grant","--principal",devPrincipal(viewer),"--role","viewer","--scope","*");
    const writer=await opened(id), other=await opened(id,viewer);
    try {
      const card=(chat,input)=>chat.locator('[data-input="'+input+'"]');
      const chats=await Promise.all([writer,other].map(({page})=>inChat(page,page.locator('[data-comment="review"]'))));
      const [edit,read]=chats, one=card(edit,"q1"), many=card(edit,"surfaces"), free=card(edit,"q2");
      await eventually("editor controls ready",()=>one.getByRole("button",{name:"Yes"}).isEnabled());
      assert(await one.locator("[data-option=Yes]").getAttribute("data-recommended")==="true","recommended option marked");
      for(const [kind,input] of [["choice",one],["multi",many],["text",free]]) await questionShot(input,"message-"+kind);
      assert(await edit.locator(".tq-item").count()===3,"example in code adds no control or ordinal");
      const readonly=read.locator(".tq-item");
      await eventually("three viewer explanations",async()=>await readonly.getByText(/editing access is required/i).count()===3);
      assert(await readonly.locator("button:enabled,input:enabled,textarea:enabled").count()===0,"all viewer inputs disabled");
      const key="menger.answer.review.";
      async function answer(suffix,input,value,by="owner") {
        await eventually("stored answer "+suffix,()=>JSON.stringify(props(id)[key+suffix]?.value)===JSON.stringify(value));
        const record=props(id)[key+suffix];
        assert(Object.keys(record).sort().join()==="at,by,value" && record.by===by && record.at>=at,"answer envelope");
        const seen=card(read,input);
        await eventually("watched value, author and timestamp",async()=>{
          const time=seen.locator("[data-field=answer] time");
          return await time.count()===1 && (await time.getAttribute("datetime"))===new Date(record.at).toISOString()
            && (await seen.locator("[data-field=answer]").innerText()).split("·").slice(0,2).map(s=>s.trim()).join("|")===
              (Array.isArray(value) ? value.join(", ") : value)+"|"+by;
        });
        return record;
      }
      await one.locator("[data-option=Yes]").click(); await answer("open.q1","q1","Yes");
      await many.getByLabel("Desktop").check(); await many.getByLabel("Phone").check();
      await many.getByRole("button",{name:"save"}).click(); await answer("checks.surfaces","surfaces",["desk","phone"]);
      await free.getByRole("textbox").fill("Leave the notes visible.");
      await free.getByRole("textbox").press("Control+Enter"); await answer("checks.q2","q2","Leave the notes visible.");
      await questionShot(free,"message-answered");
      await one.locator("[data-option=Wait]").click(); const changed=await answer("open.q1","q1","Wait");
      await one.getByRole("button",{name:"clear"}).click();
      await confirmContent(writer.page);
      await eventually("clear removes the key and reopens both cards",async()=>!Object.hasOwn(props(id),key+"open.q1")
        && await one.getAttribute("data-state")==="open" && await card(read,"q1").getAttribute("data-state")==="open");
      await writer.page.keyboard.press("Control+z");
      await eventually("undo restores the same answer",()=>JSON.stringify(props(id)[key+"open.q1"])===JSON.stringify(changed));
      await answer("open.q1","q1","Wait");
      assert(await card(read,"q1").getByRole("button",{name:"clear"}).isDisabled(),"viewer cannot clear a written answer");
      // A failed answer keeps the draft. The total JSON of the note is limited to 64 KiB.
      await free.getByRole("textbox").fill("x".repeat(65000));
      await free.getByRole("button",{name:"save"}).click();
      await free.getByText(/65536|64 KiB/).waitFor();
      assert((await free.getByRole("textbox").inputValue()).length===65000 && props(id)[key+"checks.q2"].value==="Leave the notes visible.","size refusal preserves draft and answer");
    } finally { await writer.context.close(); await other.context.close(); }
  });

  async function checkMessageControls(chat, turns) {
    const messages=chat.locator(".turn");
    assert(await messages.count()===turns,"the opening and every expected reply are present");
    assert(await messages.locator(".who :is(button,[role=button])").count()===0,"message headers have no buttons");
    assert(await messages.getByRole("button",{name:/delete (response|message|reply)/i,includeHidden:true}).count()===0,"no message has a delete control");
  }

  await test("deleting_a_thread_and_undoing_it_restores_both_siblings_answers",async()=>{
    const id=make([cell()]), at=Date.now(), root="menger.answer.review.", reply="menger.reply.review.";
    const records={"menger.comment.review":{text:"Review the sidebars",at,x:30,y:120},
      [reply+"part"]:{text:textQuestion,by:"builder",at},[reply+"part.2"]:{text:textQuestion,at:at+1},
      [root+"part.q1"]:{value:"One",by:"builder",at},[root+"part.2.q1"]:{value:"Two",by:"builder",at:at+1}};
    patch(id,records);
    const before=props(id);
    const restored=()=>{
      const kept=props(id);
      return Object.keys(records).every(key=>JSON.stringify(kept[key])===JSON.stringify(before[key]));
    };
    await visit(id,async page=>{
      const chat=await inChat(page,page.locator('[data-comment="review"]'));
      await checkMessageControls(chat,3);
      const trigger=chat.locator("[data-chat-head]").getByLabel("Delete comment");
      const prompt=page.getByRole("alertdialog",{name:/this comment.*2 responses.*saved answers/});
      await trigger.click(); await prompt.waitFor();
      await page.keyboard.press("Escape"); await prompt.waitFor({state:"detached"});
      assert(await chat.isVisible() && restored(),"Escape keeps both responses and their answers");
      await trigger.click(); await confirmContent(page);
      await eventually("confirmation removes the thread and its answers",()=>{
        const kept=props(id); return Object.keys(records).every(key=>!Object.hasOwn(kept,key));
      });
      await page.keyboard.press("Control+z");
      await eventually("undo restores both responses and their respective answers",restored);

      patch(id,{[reply+"part"]:null,[root+"part.q1"]:null});
      const kept=props(id);
      assert(!kept[reply+"part"] && !kept[root+"part.q1"] &&
        JSON.stringify(kept[reply+"part.2"])===JSON.stringify(before[reply+"part.2"]) &&
        JSON.stringify(kept[root+"part.2.q1"])===JSON.stringify(before[root+"part.2.q1"]),
        "a props write can remove an agent response and its answer while preserving its sibling");
    });
  });

  await test("a_question_inside_a_fold_stays_in_the_fold_and_saves",async()=>{
    const id=make([cell()]), cid="folded";
    const text=['<m-details summary="Review the sidebar">',"Before the question.",textQuestion,"After the question.","</m-details>"].join("\n\n");
    patch(id,{["menger.comment."+cid]:{text,at:Date.now(),x:30,y:120}});
    await visit(id,async page=>{
      const chat=await inChat(page,page.locator('[data-comment="folded"]'));
      const fold=chat.getByRole("button",{name:"Review the sidebar"});
      await fold.waitFor();
      await eventually("the closed fold is readable",async()=>await chat.locator(".fallback").count()===0);
      const box=chat.locator(".det-body textarea");
      assert(await fold.getAttribute("aria-expanded")==="false" && await box.count()===1,"question in the folded body");
      await fold.click();
      await box.fill("Keep the outline."); await box.press("Control+Enter");
      await eventually("answer to folded question",()=>props(id)["menger.answer.folded.open.q1"]?.value==="Keep the outline.");
      assert(await fold.getAttribute("aria-expanded")==="true" && (await chat.locator(".det-body").innerText()).includes("After the question."),"surrounding prose and disclosure survive the answer");
    });
  });

  await test("a_phone_reader_answers_at_full_and_keyboard_height",async()=>{
    const id=make([cell()]);
    patch(id,{"menger.comment.phoneask":{x:25,y:90,text:[choiceQuestion,multiQuestion,textQuestion].join("\n\n"),at:Date.now()}});
    const {page,context}=await openPage("#/note/"+id);
    try {
      await page.setViewportSize({width:390,height:844}); await page.reload();
      await page.getByRole("tab",{name:"Live pages"}).click();
      const pin=page.locator('[data-comment="phoneask"]');
      await pin.waitFor({state:"attached"}); await pin.evaluate(el=>el.click());
      const chat=page.locator("[data-comment-chat]");
      await chat.getByRole("button",{name:"Yes",exact:true}).click();
      await eventually("phone choice saved",()=>props(id)["menger.answer.phoneask.open.q1"]?.value==="Yes");
      const targets=chat.locator(".tq-item button, .tq-item .tq-tick, .tq-item textarea");
      for(const target of await targets.all()) {
        const b=await target.boundingBox(); assert(b.width>=44 && b.height>=44,"44px question target "+JSON.stringify(b));
      }
      const input=chat.locator(".tq-item textarea");
      await input.focus(); await input.fill("Save with the keyboard up");
      await shot(page,"questions-390x844");
      await page.setViewportSize({width:390,height:508});
      await eventually("short viewport",async()=>(await chat.boundingBox()).height===508);
      await input.scrollIntoViewIfNeeded();
      assert(await input.evaluate(el=>el===document.activeElement),"keyboard field stays focused");
      const save=chat.locator('[data-input=q3] button[data-action=answer]');
      await save.scrollIntoViewIfNeeded();
      for(const el of [input,save]) {
        const r=await el.boundingBox(); assert(r.x>=0 && r.x+r.width<=390 && r.y>=0 && r.y+r.height<=508,"controls fit above keyboard");
      }
      await shot(page,"questions-390x508");
      await save.click(); await eventually("phone text saved",()=>props(id)["menger.answer.phoneask.open.q3"]?.value==="Save with the keyboard up");
    } finally {await context.close();}
  });

  await test("the_ticket_questions_panel_shares_all_three_message_controls",async()=>{
    const file=path.join(path.dirname(session),"reference-questions.md");
    const decision=choiceQuestion.replace("<m-input>",'<m-decision id="ship">').replace("</m-input>","</m-decision>")
      .replace("<m-option recommended>Yes",'<m-option name="Yes" recommended>Yes').replace("<m-option>Wait",'<m-option name="Wait">Wait');
    fs.writeFileSync(file,[decision,multiQuestion,textQuestion.replace("<m-input ",'<m-input id="detail" ')].join("\n\n"));
    const t=sy("tickets","create","--epic",epic,"--parent",ticket,"--title","Sidebar review","--body","@"+file).find(e=>e.ticket).ticket.id;
    const {page,context}=await openPage("#/ticket/"+t);
    try {
      const panel=page.locator("[data-surface=ticket-questions]");
      for(const kind of ["choice","multi","text"]) {
        const card=panel.locator('[data-kind="'+kind+'"]');
        await card.waitFor();
        assert(await card.locator("button:enabled").count()>0,"real ticket "+kind+" has controls");
        await questionShot(card,"ticket-"+kind);
      }
      const text=panel.locator('[data-kind=text]');
      await text.getByRole("textbox").fill("Leave the notes visible.");
      await text.getByRole("button",{name:"save"}).click();
      await text.locator("[data-field=answer]").waitFor();
      await questionShot(text,"ticket-answered");
    } finally {await context.close();}
  });

  await test("messages_keep_their_words_until_the_renderer_draws_and_when_it_is_missing",async()=>{
    const cid="waiting", id=make([cell()]), at=Date.now();
    patch(id,{["menger.comment."+cid]:{text:"Read the **opening**",x:25,y:90,at},
      ["menger.reply."+cid+".later"]:{text:"Earlier **reply**\n\n"+choiceQuestion,at:at+1}});
    for (const missing of [false,true]) {
      // The normal app caches immutable modules in its service worker. Exercise the
      // actual network request in a fresh browser context for each response.
      const context=await ctx.browser.newContext({serviceWorkers:"block",viewport:{width:1440,height:960}});
      await context.addCookies((await browserSession(server.origin,"owner")).cookies);
      const page=await context.newPage();
      let requested=false;
      const resume=Promise.withResolvers();
      try {
        await page.goto(server.origin+"/app/#/note/"+id);
        await page.locator('[data-comment="'+cid+'"]').waitFor();
        const moduleURL=await page.evaluate(()=>{
          const version=document.querySelector('meta[name="menger-ui-version"]').content;
          const file="/app/"+version+"/components/body-content.js";
          const imports=JSON.parse(document.getElementById("plexus-ui-files")?.textContent??"{}").imports;
          return new URL(imports?.[file]??file,location.href).href;
        });
        await page.route(moduleURL,async route=>{
          requested=true;
          await resume.promise;
          if (missing) await route.fulfill({status:404,body:"Version unavailable"});
          else await route.continue();
        });
        await page.locator('[data-comment="'+cid+'"]').click();
        await eventually("the rich module request is held",()=>requested);
        const chat=page.locator("[data-comment-chat]");
        const fallback=chat.locator(".fallback");
        assert((await fallback.locator("strong").allTextContents()).join(" ")==="opening reply","both visible turns start as sanitized Markdown");
        assert(await fallback.first().isVisible()&&await fallback.last().isVisible(),"opening and reply have layout during the request");
        assert((await fallback.last().innerText()).includes("Ship the sidebars now?"),"question words precede the controls");
        if (missing) {
          const failed=page.waitForResponse(r=>r.url()===moduleURL&&r.status()===404);
          resume.resolve(); await failed;
          assert(await fallback.count()===2&&await fallback.first().isVisible()&&await fallback.last().isVisible(),"the missing renderer leaves both messages readable");
        } else {
          resume.resolve();
          await chat.locator("[data-ticket-body] strong").first().waitFor();
          await eventually("both drawn bodies have replaced their fallback",async()=>await fallback.count()===0&&
            (await chat.locator("[data-ticket-body] strong").allTextContents()).join(" ")==="opening reply");
          // A mounted component can lose its drawing. Its element alone cannot replace the words.
          await chat.locator("[data-ticket-body]").first().evaluate(el=>el.replaceChildren());
          await fallback.getByText("opening",{exact:true}).waitFor();
          assert(await fallback.count()===1,"the other, still drawn turn is untouched");
        }
      } finally { resume.resolve(); await context.close(); }
    }
  });

  await test("a_reader_sizes_the_chat_by_corner_edge_and_head_and_keeps_it",async()=>{
    const id=make([cell()]), cid="sized";
    const mock='<m-mockup width="800" height="120">\n<h2>800 pixels</h2>\n</m-mockup>';
    patch(id,{["menger.comment."+cid]:{text:mock,x:25,y:90,at:Date.now()}});
    await visit(id,async p=>{
      await p.setViewportSize({width:2200,height:1200});
      const pin=p.locator('[data-comment="'+cid+'"]'), chat=p.locator("[data-comment-chat]");
      const open=async()=>{await pin.click(); await chat.waitFor();};
      const grip=async(edge,dx,dy)=>{
        const r=await chat.locator('[data-resize="'+edge+'"]').boundingBox();
        await drag(p,r.x+r.width/2,r.y+r.height/2,dx,dy);
      };
      const dimensions=async(w,h)=>{
        const r=await chat.boundingBox();
        near(r.width,w,"chat width",1); near(r.height,h,"chat height",1);
      };
      await open(); await dimensions(390,640);
      await grip("se",160,80); await dimensions(550,720);
      await grip("e",60,0); await dimensions(610,720);
      await chat.getByRole("button",{name:"Close comment"}).click();
      await open(); await dimensions(610,720);
      await p.reload(); await open(); await dimensions(610,720);
      await grip("se",-300,-160); await dimensions(390,640);
      const desk=await bounds(p,viewport);
      await chat.getByRole("button",{name:"Fill canvas"}).click();
      const filled=await chat.boundingBox();
      near(filled.x,desk.x+8,"left bound"); near(filled.y,desk.y+8,"top bound");
      await dimensions(desk.width-16,desk.height-16);
      const words=chat.locator("[data-chat-words]"), frame=words.locator('iframe[data-buffer=shown]');
      await frame.contentFrame().getByText("800 pixels").waitFor();
      near((await frame.boundingBox()).width,800,"whole fixed-width mockup at natural size");
      assert(await words.evaluate(el=>el.scrollWidth===el.clientWidth),"the full mockup fits inline");
      await grip("se",100,100); await dimensions(desk.width-16,desk.height-16);
      await p.keyboard.press("Escape"); await open();
      await dimensions(desk.width-16,desk.height-16);
      // Full still follows the canvas after another reload.
      await p.reload(); await open();
      await p.setViewportSize({width:1440,height:960});
      await eventually("the maximized preference follows a smaller canvas",async()=>{
        const d=await bounds(p,viewport), r=await chat.boundingBox();
        return Math.abs(r.width-d.width+16)<1&&Math.abs(r.height-d.height+16)<1;
      });
      await chat.getByRole("button",{name:"Phone size"}).click(); await dimensions(390,640);
    });
  });

  await test("wide_content_scrolls_inside_its_box_at_both_phone_heights",async()=>{
    const id=make([cell()]), cid="rich-phone", now=Date.now();
    const logo=fs.readFileSync(new URL("../../landing/icons/apple-touch-icon.png",import.meta.url)).toString("base64");
    const raw=['<figure style="margin:0"><img width="54" alt="Menger" src="data:image/png;base64,'+logo+'"></figure>',
      '| Review | State |\n| --- | --- |\n| Mobile layout | Ready |',
      '<m-mockup height="64" label="Inline mockup">\n<button>Open review</button>\n</m-mockup>',
      '<p id="raw-state">Loading review</p><script>document.querySelector("#raw-state").textContent="Review loaded inside the frame"</script>'].join('\n\n');
    const wide='<m-mockup width="800" height="90" label="Wide layout">\n<h3>Queue overview</h3><p>Owner · Status · Updated</p>\n</m-mockup>';
    patch(id,{["menger.comment."+cid]:{text:wide,x:100,y:160,at:now},
      ["menger.reply."+cid+".mixed"]:{text:raw,at:now+1,by:"builder"}});
    const {page:p,context}=await openPage("#/note/"+id);
    try {
      await p.setViewportSize({width:390,height:844}); await p.reload();
      await p.getByRole("tab",{name:"Live pages"}).click();
      const pin=p.locator('[data-comment="'+cid+'"]');
      await pin.waitFor({state:"attached"}); await pin.evaluate(el=>el.click());
      const chat=p.locator("[data-comment-chat]"), words=chat.locator("[data-chat-words]");
      const fixed=words.locator('iframe[data-buffer=shown]');
      const fr=chat.locator('[data-reply-text] iframe[data-buffer=shown]').contentFrame();
      await fr.getByText("Review loaded inside the frame",{exact:true}).waitFor();
      await fr.frameLocator("iframe").getByRole("button",{name:"Open review"}).waitFor();
      assert(await fr.locator("img").evaluate(img=>img.complete&&img.naturalWidth>0)&&await fr.locator("td").count()===2,"the mixed raw message drew its picture, table, nested mockup and script");
      for(const height of [844,508]){
        await p.setViewportSize({width:390,height});
        if(height===508) await chat.getByLabel("Respond").focus();
        await eventually("the phone fills the available height",async()=>(await chat.boundingBox()).height===height);
        const field=chat.getByLabel("Respond"), before=await field.boundingBox();
        near((await fixed.boundingBox()).width,800,"the fixed-width frame keeps its width");
        // Round five replaces round two's sideways message: only the artifact pans.
        const pan=words.locator("[data-artifact=mockup] .pan");
        assert(await pan.evaluate(el=>{el.scrollLeft=150; return el.scrollLeft===150;}),"the reader can pan the wide mockup");
        assert(await words.evaluate(el=>{el.scrollLeft=150; return el.scrollWidth===el.clientWidth && !el.scrollLeft;}),"the message fits its column");
        assert(await p.evaluate(()=>document.documentElement.scrollWidth===innerWidth)&&await chat.evaluate(el=>el.scrollWidth===el.clientWidth),"the page and dialog fit");
        const after=await field.boundingBox();
        near(after.x,before.x,"field stays put");
        assert(after.y+after.height<=height&&after.y>height-90,"composer at the foot");
        await pan.evaluate(el=>{el.scrollLeft=0;});
        await chat.locator("[data-chat-talk]").evaluate(el=>{el.scrollTop=el.scrollHeight;});
        await shot(p,"rich-phone-390x"+height);
        const rawBox=chat.locator('[data-artifact=html]');
        await rawBox.getByLabel("Enlarge html").click();
        await rawBox.locator('iframe[data-buffer=shown]').contentFrame().getByText("Review loaded inside the frame",{exact:true}).waitFor();
        near((await rawBox.boundingBox()).width,390,"mixed raw frame opens at window width");
        await p.keyboard.press("Escape"); await rawBox.getByLabel("Enlarge html").waitFor();
      }
    } finally {await context.close();}
  });

  await test("each_message_artifact_scrolls_and_opens_alone_in_four_chat_sizes",async()=>{
    const id=make([cell()]), cid="artifacts", at=Date.now();
    const {page:p,context}=await opened(id);
    try {
      // Exercise a distinct frame origin without a network request. This host is
      // already permitted by the fixture page's frame-src policy.
      const origin="https://www.figma.com";
      await context.route(origin+"/**",r=>r.fulfill({contentType:"text/html",body:"<h1>Live review board</h1>"}));
      await p.reload();
      await p.evaluate(origin=>{
        const meta=document.createElement("meta"); meta.name="menger-live-origin"; meta.content=origin; document.head.prepend(meta);
      },origin);
      const keep=(name,buffer)=>{
        const file=path.join(path.dirname(session),"artifact.b64"); fs.writeFileSync(file,buffer.toString("base64"));
        const [fileInfo]=sy("media","put","--note",id,"--name",name,"--data","@"+file);
        assert(fileInfo.hash,"stored "+name); return "media:"+fileInfo.hash;
      };
      // The video has actual dimensions before it plays. Draw the picture and
      // the clip from the same canvas so the preview is recognizable at every size.
      const media=await p.evaluate(async()=>{
        const canvas=document.createElement("canvas"); canvas.width=1100; canvas.height=760;
        const pen=canvas.getContext("2d"); pen.fillStyle="#25475b"; pen.fillRect(0,0,1100,760);
        pen.fillStyle="#fcf0d2"; pen.font="46px sans-serif"; pen.fillText("Layout review",42,86);
        const stream=canvas.captureStream(6), rec=new MediaRecorder(stream,{mimeType:"video/webm"});
        const chunks=[]; rec.ondataavailable=e=>chunks.push(e.data);
        const done=new Promise(resolve=>rec.onstop=resolve); rec.start();
        pen.fillRect(42,132,680,4); await new Promise(r=>setTimeout(r,220)); rec.stop(); await done;
        stream.getTracks().forEach(track=>track.stop());
        const bytes=new Uint8Array(await new Blob(chunks).arrayBuffer());
        return [canvas.toDataURL().split(",")[1],btoa(String.fromCharCode(...bytes))];
      });
      const [picture,video]=media.map((bytes,i)=>keep(i?"review.webm":"layout.png",Buffer.from(bytes,"base64")));
      const pdfObjects=["<< /Type /Catalog /Pages 2 0 R >>","<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 720 560] /Contents 4 0 R >>",
        "<< /Length 19 >>\nstream\n40 40 320 280 re S\nendstream"];
      let pdfData="%PDF-1.4\n";
      const offsets=pdfObjects.map((obj,i)=>{const at=pdfData.length; pdfData+=(i+1)+" 0 obj\n"+obj+"\nendobj\n"; return at;});
      const xref=pdfData.length;
      pdfData+="xref\n0 5\n0000000000 65535 f \n"+offsets.map(n=>String(n).padStart(10,"0")+" 00000 n \n").join("")+
        "trailer\n<< /Size 5 /Root 1 0 R >>\nstartxref\n"+xref+"\n%%EOF";
      const pdf=keep("layout.pdf",Buffer.from(pdfData));
      const wav=Buffer.alloc(8044,128);
      wav.write("RIFF"); wav.writeUInt32LE(wav.length-8,4); wav.write("WAVEfmt ",8); wav.writeUInt32LE(16,16);
      wav.writeUInt16LE(1,20); wav.writeUInt16LE(1,22); wav.writeUInt32LE(8000,24); wav.writeUInt32LE(8000,28);
      wav.writeUInt16LE(1,32); wav.writeUInt16LE(8,34); wav.write("data",36); wav.writeUInt32LE(8000,40);
      const audio=keep("voice.wav",wav);
      const file=keep("layout.txt",Buffer.from("Layout review notes"));
      const cols=Array.from({length:18},(_,i)=>"Section "+(i+1));
      const table=[cols,cols.map(()=>"---"),...Array.from({length:32},()=>cols)].map(row=>"| "+row.join(" | ")+" |").join("\n");
      const graph=Array.from({length:9},(_,i)=>Array.from({length:9},(_,j)=>`N${i}_${j}[Section ${i+1}.${j+1}]`).join(" --> ")).join("\n");
      const code=Array.from({length:36},(_,i)=>"row "+i+"   "+"column   ".repeat(26)).join("\n");
      const fence=(info,body)=>"```"+info+"\n"+body+"\n```";
      const text=["Review the layout samples.",'<m-mockup width="1100" height="740" label="Layout preview">\n<h1>Layout preview</h1><label>Review note <input value="Draft"></label>\n</m-mockup>',
        fence('page width="1100" height="740"','<h1>Page preview</h1>'),'<m-live width="1100" height="740" label="Live board" route="#/board"></m-live>',
        fence('html width="1100" height="740"','<h1 id="opaque">Raw HTML preview</h1>'),table,fence("mermaid","flowchart LR\n"+graph),fence("",code),
        "[![Layout]("+picture+")](#/board)","[Video]("+video+")","[Voice]("+audio+")","[File frame]("+pdf+")","[Text file]("+file+")"].join("\n\n");
      patch(id,{["menger.comment."+cid]:{text,by:"builder",x:30,y:120,at}});
      const chat=p.locator("[data-comment-chat]"), pin=p.locator('[data-comment="'+cid+'"]');
      await pin.click();
      const kinds=["mockup","page","live","html","table","diagram","code","picture","video","audio","pdf","file"];
      const pan=kind=>chat.locator('[data-artifact="'+kind+'"] .pan');
      const talk=chat.locator("[data-chat-talk]"), field=chat.getByLabel("Respond");
      for(const [name,width,height] of [["desk-phone",1440,960],["desk-filled",1440,960],["phone-tall",390,844],["phone-short",390,508]]) {
        await p.setViewportSize({width,height});
        if(name==="desk-filled") await chat.getByLabel("Fill canvas").click();
        await chat.locator("[data-artifact=live] iframe").contentFrame().getByText("Live review board").waitFor();
        await chat.locator("[data-artifact=diagram] svg").waitFor();
        await eventually("the movie has its intrinsic width",()=>pan("video").locator("video").evaluate(el=>el.videoWidth===1100));
        await eventually("all drawings replaced the words",async()=>await chat.locator(".fallback").count()===0);
        assert(await chat.locator("#opaque").count()===0,"raw HTML stays in its sandbox");
        const mock=pan("mockup").locator('iframe[data-buffer=shown]').contentFrame().locator("input");
        await mock.fill("Still here");
        await chat.locator("[data-artifact] .pan").evaluateAll(nodes=>nodes.forEach(el=>el.scrollTo(0,0)));
        await talk.evaluate(el=>el.scrollTop=0); await shot(p,"artifacts-"+name);
        for(const kind of kinds) {
          const view=pan(kind), box=chat.locator('[data-artifact="'+kind+'"]');
          const open=box.getByRole("button",{name:"Enlarge "+kind,exact:true});
          // A native audio control and a plain download are ordinarily small.
          // Also exercise an oversized rendition without enlarging their viewport.
          const compact=["audio","file"].includes(kind);
          if(compact) await view.locator("[data-media]").evaluate(el=>{el.style.minWidth="1100px"; el.style.minHeight="740px";});
          await box.scrollIntoViewIfNeeded();
          const size=await box.boundingBox(), column=await chat.locator(".message").boundingBox(), rectangle=await chat.boundingBox();
          assert(size.width<=column.width+1 && size.height<=rectangle.height*.4+1,kind+" bounded at "+name+": "+JSON.stringify(size));
          if (["table","picture","pdf"].includes(kind)) await shot(p,"artifacts-"+name+"-"+kind);
          const target=await open.boundingBox(); assert(target.width>=44 && target.height>=44,"touch target "+kind);
          const before=await talk.evaluate(el=>el.scrollTop), composer=await field.boundingBox();
          const geometry=await view.evaluate(el=>{el.scrollTo(36,36);return {x:el.scrollLeft,y:el.scrollTop,w:el.scrollWidth,h:el.scrollHeight,cw:el.clientWidth,ch:el.clientHeight};});
          assert(geometry.x>0 && geometry.y>0,"two-axis scroll "+name+" "+kind+" "+JSON.stringify(geometry));
          const outer=await chat.evaluate(el=>[el,el.querySelector(".talk"),el.querySelector(".message"),document.documentElement].map(n=>[n.className,n.scrollWidth,n.clientWidth,n.scrollLeft]));
          assert(outer.every(([,sw,cw,x])=>sw===cw && x===0),"outer widths "+kind+": "+JSON.stringify(outer));
          near(await talk.evaluate(el=>el.scrollTop),before,"list stationary while scrolling "+name+" "+kind); near((await field.boundingBox()).y,composer.y,"field stationary");
          if(compact) await view.locator("[data-media]").evaluate(el=>{el.style.minWidth=""; el.style.minHeight="";});
          for(const how of ["control","Escape","Back"]) {
            await open.click();
            const big=kind==="picture"?p.locator("dialog.artifact-picture[open]"):box.locator("xpath=self::*[contains(@class,'large')]");
            await big.waitFor(); const r=await big.boundingBox(); near(r.width,width,"opened width "+kind,1); near(r.height,height,"opened height "+kind,1);
            if(kind==="picture") near(Number(await big.locator("[data-field=stage]").getAttribute("data-scale")),1,"picture opens at natural size",.001);
            if(kind==="mockup") {
              assert(await mock.inputValue()==="Still here","same live document while enlarged");
              if(how==="control") await shot(p,"opened-"+name);
              if(how==="Escape") await mock.focus();
            }
            if(how==="control") await (kind==="picture"?big.locator("[data-action=close]"):box.getByRole("button",{name:"Close "+kind})).click();
            else if(how==="Escape") await p.keyboard.press("Escape");
            else await p.goBack();
            await open.waitFor(); assert(await chat.isVisible(),"the thread is still open");
            await eventually("back step consumed",()=>p.evaluate(()=>!history.state?.messageArtifact));
          }
        }
        assert(await mock.inputValue()==="Still here","inline mockup retains input after every close");
      }
      await p.keyboard.press("Escape"); await chat.waitFor({state:"detached"});
    } finally {await context.close();}
  });

  await test("a_horizontal_artifact_takes_arrows_and_touch_and_passes_a_vertical_wheel_to_the_list",async()=>{
    const id=make([cell()]), at=Date.now(), cid="review-wheel";
    const headings=Array.from({length:24},(_,i)=>"Column "+i);
    const table=[headings,headings.map(()=>"---"),headings].map(row=>row.join(" | ")).join("\n");
    patch(id,{["menger.comment."+cid]:{text:"Review columns\n\n"+table,x:50,y:125,at},...threadOf(cid,at)});
    await visit(id,async p=>{
      const chat=await inChat(p,p.locator('[data-comment="'+cid+'"]'));
      const list=chat.locator(".talk"), pan=chat.locator("[data-artifact=table] .pan");
      await pan.waitFor(); await list.evaluate(el=>el.scrollTop=0);
      assert(await pan.evaluate(el=>el.scrollHeight===el.clientHeight && el.scrollWidth>el.clientWidth),"only horizontal overflow");
      await pan.focus(); await p.keyboard.press("ArrowRight");
      await eventually("keyboard pans the box",()=>pan.evaluate(el=>el.scrollLeft>0));
      const r=await pan.boundingBox(), x=Math.round(r.x+r.width/2), y=Math.round(r.y+r.height/2);
      await p.mouse.move(x,y); await p.mouse.wheel(0,160);
      await eventually("ordinary wheel continues down the conversation",()=>list.evaluate(el=>el.scrollTop>0));
      assert(await pan.evaluate(el=>el.scrollTop===0),"vertical wheel leaves the box at the top");
      if(ctx.browser.browserType().name()==="chromium") {
        await list.evaluate(el=>el.scrollTop=0); await pan.evaluate(el=>el.scrollLeft=0);
        const session=await p.context().newCDPSession(p);
        try {
          await session.send("Emulation.setTouchEmulationEnabled",{enabled:true});
          await session.send("Input.dispatchTouchEvent",{type:"touchStart",touchPoints:[{x,y}]});
          for(const dx of [20,40,70,100]) await session.send("Input.dispatchTouchEvent",{type:"touchMove",touchPoints:[{x:x-dx,y}]});
          await session.send("Input.dispatchTouchEvent",{type:"touchEnd",touchPoints:[]});
          await eventually("finger pans the box",()=>pan.evaluate(el=>el.scrollLeft>0));
          assert(await list.evaluate(el=>!el.scrollLeft && !el.scrollTop),"horizontal swipe leaves the list in place");
        } finally {await session.detach();}
      }
    });
  });

  await test("keeping_or_confirming_a_thread_is_keyboard_and_touch_sized",async()=>{
    const id=make([cell()]), cid="delete-review", at=Date.now();
    const key="menger.comment."+cid, replies=Object.fromEntries(Array.from({length:13},(_,i)=>
      ["menger.reply."+cid+".r"+i,{text:"Response "+i,by:"builder",at:at+i}]));
    patch(id,{[key]:{text:"Review the layout",x:50,y:125,at},...replies});
    await visit(id,async p=>{
      const pin=p.locator('[data-comment="'+cid+'"]'), chat=await inChat(p,pin);
      await checkMessageControls(chat,14);
      const trigger=chat.locator("[data-chat-head]").getByLabel("Delete comment");
      const prompt=p.getByRole("alertdialog",{name:/this comment.*13 responses/});
      const before=props(id);
      await trigger.press("Enter"); await prompt.waitFor();
      assert(JSON.stringify(before)===JSON.stringify(props(id)),"asking changes no records");
      for(const button of await prompt.getByRole("button").all()) {
        await still(button); const r=await button.boundingBox(); assert(r.width>=44 && r.height>=44,"finger-sized choice "+JSON.stringify(r));
      }
      await p.keyboard.press("Escape"); await prompt.waitFor({state:"detached"});
      assert(await chat.isVisible() && JSON.stringify(before)===JSON.stringify(props(id)),"Escape keeps everything and the chat");
      await trigger.click(); await chat.getByLabel("Respond").click(); await prompt.waitFor({state:"detached"});
      assert(JSON.stringify(before)===JSON.stringify(props(id)),"outside keeps everything");
      await trigger.press("Enter");
      await prompt.getByRole("button",{name:"Confirm"}).press("Enter");
      await eventually("confirmed records removed",()=>{
        const after=props(id);
        return !after[key] && Object.keys(replies).every(k=>!after[k]);
      });
      await p.keyboard.press("Control+z");
      await eventually("undo restores the exact records",()=>{const after=props(id);return Object.keys(before).every(k=>JSON.stringify(after[k])===JSON.stringify(before[k]));});
    });
  });

  await test("in_a_phone_s_window_the_chat_is_the_whole_window_and_its_field_is_on_the_keyboard",async()=>{
    const id=make([cell()]);
    const at0=Date.now()-3600000, A="aaaaaaaa-0001";
    patch(id,{["menger.comment."+A]:{text:longWords,x:300,y:120,frame:null,at:at0},...threadOf(A,at0)});
    const whole=async(p,w,h,name)=>{
      const chat=p.locator('[data-comment-chat="'+A+'"]');
      await chat.waitFor();
      await still(chat);
      let c;
      await eventually("the chat is the whole window, "+name,async()=>{c=await chat.boundingBox(); return Math.abs(c.x)<=.5&&Math.abs(c.y)<=.5&&Math.abs(c.width-w)<=.5&&Math.abs(c.height-h)<=.5;}).catch(e=>{throw Error(e.message+": "+JSON.stringify(c));});
      assert(await p.evaluate(([x,y])=>!!document.elementFromPoint(x,y)?.closest("[data-comment-chat]"),[w/2,h/2]),"and is on top, "+name);
      const close=await chat.getByRole("button",{name:"Close comment"}).boundingBox(), field=await chat.getByLabel("Respond").boundingBox(), send=await chat.getByRole("button",{name:"Send response"}).boundingBox();
      assert(close.y>=0&&close.y+close.height<=60&&close.width>=44&&close.height>=44,"its close is at the top, a thumb's size, "+name+": "+JSON.stringify(close));
      const small = await chat.locator("button, textarea, label:has(input[type=file])").evaluateAll(nodes =>
        nodes.filter(node => { const r = node.getBoundingClientRect(); return r.width < 44 || r.height < 44; })
          .map(node => node.getAttribute("aria-label") || node.textContent));
      assert(small.length === 0, "every chat control has a 44 px touch target, "+name+": "+JSON.stringify(small));
      assert(field.y+field.height<=h+.5&&field.y>h-90&&field.height>=44&&send.height>=44&&send.y+send.height<=h+.5,"the field and Send are at the foot, a thumb's size, "+name+": "+JSON.stringify([field,send]));
      // Body marks mount asynchronously. Measure the last drawn reply after that layout.
      const lastReply=chat.locator("[data-reply]").last();
      await lastReply.locator("[data-surface=ticket-view]").waitFor();
      await eventually("the last response is in view above the field, "+name,async()=>{
        const talk=await chat.locator("[data-chat-talk]").boundingBox(), last=await lastReply.boundingBox();
        return last.y>=talk.y-1&&last.y+last.height<=talk.y+talk.height+1&&talk.y+talk.height<=field.y+1;
      });
      assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),"nothing runs off the side, "+name);
      return chat;
    };
    // A phone on its side is a window the canvas is drawn in today (844 by 390): the chat is the whole window.
    await visit(id,async p=>{
      await p.setViewportSize({width:844,height:390});
      const pin=p.locator('[data-comment="'+A+'"]');
      await pin.waitFor();
      await pin.evaluate(el=>el.click());
      const chat=await whole(p,844,390,"on its side");
      await shot(p,"phone-landscape");
      // A deliberate drag detaches the full-screen panel.
      const head=await chat.locator("[data-chat-head]").boundingBox();
      await drag(p,head.x+120,head.y+head.height/2,60,60);
      const floating=await chat.boundingBox();
      assert(floating.x>=8 && floating.y>=8 && floating.x+floating.width<=844 && floating.y+floating.height<=390 && floating.height<390,"the floating panel fits the phone");
      await p.emulateMedia({reducedMotion:"no-preference"});
      const closing = await chat.evaluate(async el => {
        const before = el.getBoundingClientRect();
        el.querySelector('button[aria-label="Close comment"]').click();
        const deadline = performance.now() + 2000;
        let animation;
        do {
          await new Promise(requestAnimationFrame);
          animation = el.getAnimations().find(a => a.effect.getKeyframes().some(f => "scale" in f));
        } while (!animation && el.isConnected && performance.now() < deadline);
        if (!animation) throw Error("the mounted chat has no close animation");
        animation.pause();
        animation.currentTime = animation.effect.getTiming().duration / 2;
        await new Promise(requestAnimationFrame);
        const during = el.getBoundingClientRect();
        animation.finish();
        return {x: during.x-before.x, y: during.y-before.y, width: during.width-before.width, height: during.height/before.height};
      });
      assert(Math.abs(closing.x)<1 && Math.abs(closing.y)<1 && Math.abs(closing.width)<1 && closing.height>0.1 && closing.height<0.9,
        "the same dialog shrinks toward its own top edge: "+JSON.stringify(closing));
      await eventually("its close closes it",async()=>await chat.count()===0);
    });
    // Upright, enter the real desk from the text.
    {
      const {page:p,context}=await openPage("#/note/"+id,{signedIn:true});
      try {
        await p.setViewportSize({width:390,height:844});
        await p.reload();
        await p.getByRole("tab",{name:"Live pages"}).click();
        const pin=p.locator('[data-comment="'+A+'"]');
        await pin.waitFor({state:"attached"});
        await pin.evaluate(el=>el.click());
        const chat=await whole(p,390,844,"upright");
        await shot(p,"phone-upright");
        // The keyboard up: the window is as tall as the keyboard leaves. The field is on it, the last response still in view.
        await chat.getByLabel("Respond").focus();
        await p.setViewportSize({width:390,height:508});
        await whole(p,390,508,"with the keyboard up");
        await p.keyboard.type("From the phone");
        await shot(p,"phone-keyboard");
        await chat.getByRole("button",{name:"Send response"}).click();
        await eventually("Send keeps the response",()=>Object.entries(props(id)).some(([k,v])=>k.startsWith("menger.reply."+A+".")&&v?.text==="From the phone"));
        await eventually("and it is the last, in view",async()=>(await chat.locator("[data-reply-text]").last().textContent()).trim()==="From the phone");
        await whole(p,390,508,"after a response is sent");
        await p.setViewportSize({width:390,height:844});
        await whole(p,390,844,"with the keyboard down again");
        await p.keyboard.press("Escape");
        await eventually("Escape closes it",async()=>await chat.count()===0);
      } finally { await context.close(); }
    }
  });

  // APP-131. Owner, 2026-12-04, of the chat: "my name should be a commenter". The note's page hands the reader's name
  // (members.mine) to both sections; what the reader pins, answers and resolves carries it as `by`.
  await test("a_comment_a_response_and_a_resolving_made_on_the_page_say_the_reader_s_name",async()=>{
    const id=make([cell()]);
    const old="0ld00000-0001";
    patch(id,{["menger.comment."+old]:{text:"Written before names",x:150,y:300,frame:null,at:Date.now()-600000},["menger.reply."+old+".r1"]:{text:"And an answer before names",at:Date.now()-500000}});
    const kept=prefix=>Object.entries(props(id)).filter(([k,v])=>k.startsWith(prefix)&&v).map(([k,v])=>({...v,key:k}));
    let cid;
    await visit(id,async p=>{
      const d=await bounds(p,viewport);
      const toggle=p.getByRole("button",{name:/^Comment/});
      await p.locator('[data-comment="'+old+'"]').waitFor();
      await eventually("the page has the reader's name",async()=>(await p.locator("live-canvas").first().evaluate(el=>el.closest("[data-reader]")?.getAttribute("data-reader")??el.parentElement?.getAttribute("data-reader")??null))==="owner");
      // The owner pins a comment.
      await toggle.click();
      await p.mouse.click(d.x+150,d.y+150);
      await p.keyboard.type("Mine, by name"); await p.keyboard.press("Enter");
      await eventually("the comment is kept with his name",()=>kept("menger.comment.").some(c=>c.text==="Mine, by name"&&c.by==="owner"));
      cid=kept("menger.comment.").find(c=>c.text==="Mine, by name").key.slice("menger.comment.".length);
      await p.keyboard.press("Escape");
      await eventually("Comment is off",async()=>await toggle.getAttribute("aria-pressed")==="false");
      const chat=await inChat(p,p.locator('[data-comment="'+cid+'"]'));
      await eventually("the chat says his name on the comment",async()=>(await chat.locator(".turn.first .who i").textContent().catch(()=>""))==="owner"&&await chat.locator(".turn.first").getAttribute("data-comment-by")==="owner");
      // He responds.
      await chat.getByLabel("Respond").click();
      await p.keyboard.type("And my answer"); await p.keyboard.press("Enter");
      await eventually("the response is kept with his name",()=>kept("menger.reply."+cid+".").some(r=>r.text==="And my answer"&&r.by==="owner"));
      await eventually("and the chat says it",async()=>(await chat.locator("[data-reply]").last().getAttribute("data-reply-by"))==="owner"&&(await chat.locator("[data-reply] .who i").last().textContent())==="owner");
      // He resolves it.
      await chat.getByRole("button",{name:"Resolve comment"}).click();
      await eventually("the resolving carries his name",()=>props(id)["menger.resolved."+cid]?.by==="owner");
    });
    // After a reload, and to another reader, the same names; what was written before names says so.
    {
      // Another reader, on a page of their own: the same names; what was written before names says it has none.
      const other=await opened(id,"canvas-reader");
      try {
        const p=other.page;
        await p.locator('[data-comment="'+old+'"]').waitFor();
        const before=await inChat(p,p.locator('[data-comment="'+old+'"]'));
        assert((await before.locator(".turn.first .who").textContent()).includes("no name")&&(await before.locator("[data-reply] .who").first().textContent()).includes("no name")&&await before.locator(".who i").count()===0,"a comment and a response written before names say they have none");
        await p.keyboard.press("Escape");
        await p.locator("[data-resolved-count]").click();
        const pin=p.locator('[data-comment="'+cid+'"]');
        await pin.waitFor();
        const chat=await inChat(p,pin);
        assert((await chat.locator(".turn.first .who i").textContent())==="owner"&&(await chat.locator("[data-reply] .who i").last().textContent())==="owner","another reader, after a load of their own, reads his name on the comment and the response");
        assert((await chat.locator("[data-comment-resolved]").textContent()).includes("resolved by owner"),"and who resolved it");
        // What the other reader writes says their name, not his.
        await chat.getByLabel("Respond").click();
        await p.keyboard.type("From the other"); await p.keyboard.press("Enter");
        let theirs;
        await eventually("the other reader's response carries a name of their own",()=>{theirs=kept("menger.reply."+cid+".").find(r=>r.text==="From the other"); return !!theirs?.by&&theirs.by!=="owner";}).catch(e=>{throw Error(e.message+": "+JSON.stringify(theirs));});
      } finally { await other.context.close(); }
    }
  });

  // APP-131. Owner, 2026-12-04: "make sure this chat can accept media".
  await test("a_picture_pasted_picked_or_dropped_into_the_chat_is_kept_for_the_note_and_shown_to_every_reader",async()=>{
    const id=make([cell()]);
    const cid="media000-0001";
    patch(id,{["menger.comment."+cid]:{text:"Show me",x:150,y:150,frame:null,at:Date.now()-60000}});
    // Three PNGs of their own bytes (1 by 1, a different colour each), so each is kept under its own hash.
    const png=n=>["iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==","iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==","iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg=="][n];
    const replies=()=>Object.entries(props(id)).filter(([k,v])=>k.startsWith("menger.reply."+cid+".")&&v).map(([,v])=>v).sort((a,b)=>a.at-b.at);
    const give=(p,kind,b64,name)=>p.locator('[data-comment-chat="'+cid+'"]').evaluate((el,[kind,b64,name])=>{
      const bytes=Uint8Array.from(atob(b64),c=>c.charCodeAt(0)), dt=new DataTransfer();
      dt.items.add(new File([bytes],name,{type:"image/png"}));
      if (kind==="paste") el.querySelector("textarea").dispatchEvent(new ClipboardEvent("paste",{clipboardData:dt,bubbles:true,cancelable:true}));
      else el.querySelector(".talk").dispatchEvent(new DragEvent("drop",{dataTransfer:dt,bubbles:true,cancelable:true}));
    },[kind,b64,name]);
    const LINK=/^!\[(\w+)\]\(media:([0-9a-f]{64})\)$/;
    const hashes=[];
    await visit(id,async p=>{
      const chat=await inChat(p,p.locator('[data-comment="'+cid+'"]')), field=chat.getByLabel("Respond");
      const drawn=async l=>await l.evaluate(img=>img.decode().then(()=>img.naturalWidth,()=>0));
      // Pasted into the field, with words already written: the words stay, the picture's link is under them.
      await field.click(); await p.keyboard.type("Here it is");
      await give(p,"paste",png(0),"pasted.png");
      const attached=chat.locator("[data-comment-attached]");
      await eventually("the pasted picture is previewed above the field",async()=>await attached.count()===1);
      assert(await field.inputValue()==="Here it is","the words stay and the picture's link is not shown in the field");
      assert(replies().length===0,"nothing is sent yet");
      await field.focus(); await p.keyboard.press("Enter");
      await eventually("the message is kept with the picture's address",()=>replies().length===1&&/^Here it is\n\n!\[pasted\]\(media:[0-9a-f]{64}\)$/.test(replies()[0].text));
      hashes.push(/media:([0-9a-f]{64})/.exec(replies()[0].text)[1]);
      const first=chat.locator("[data-reply-text]").last().locator("img");
      await eventually("the chat shows the picture",async()=>await first.count()===1&&(await first.getAttribute("src")).endsWith("/media/"+hashes[0])&&await drawn(first)===1);
      // Picked with the field's own button.
      await chat.locator("[data-chat-file]").setInputFiles({name:"picked.png",mimeType:"image/png",buffer:Buffer.from(png(1),"base64")});
      await eventually("the picked picture is previewed",async()=>await attached.count()===1&&await field.inputValue()==="");
      await chat.getByRole("button",{name:"Send response"}).click();
      await eventually("and is sent",()=>replies().length===2&&LINK.test(replies()[1].text));
      hashes.push(LINK.exec(replies()[1].text)[2]);
      // Dropped on the chat.
      await give(p,"drop",png(2),"dropped.png");
      await eventually("the dropped picture is previewed",async()=>await attached.count()===1&&(await attached.locator("img").getAttribute("alt"))==="dropped");
      await field.focus(); await p.keyboard.press("Enter");
      await eventually("and is sent",()=>replies().length===3&&LINK.test(replies()[2].text));
      hashes.push(LINK.exec(replies()[2].text)[2]);
      assert(new Set(hashes).size===3,"three pictures, three addresses: "+hashes.map(h=>h.slice(0,8)));
      assert(new URL(p.url()).hash==="#/note/"+id&&await p.evaluate(()=>performance.getEntriesByType("navigation").length)===1,"the drop did not take the page elsewhere");
      // One too large for a message is not sent; it says so, and the words written stay.
      await field.click(); await p.keyboard.type("Too big, this one");
      await chat.locator("[data-chat-file]").setInputFiles({name:"huge.bin",mimeType:"application/octet-stream",buffer:Buffer.alloc(7*1024*1024+1)});
      await eventually("it says the file was not sent",async()=>(await chat.locator("[data-chat-unsent]").textContent().catch(()=>""))?.includes("huge.bin is larger than 7 MiB"));
      assert(await field.inputValue()==="Too big, this one"&&replies().length===3,"the words written stay, and nothing was sent");
    });
    // Another reader, on a load of their own: the three pictures, from the media service, kept for the note.
    const other=await opened(id,"canvas-reader");
    try {
      const p=other.page;
      const chat=await inChat(p,p.locator('[data-comment="'+cid+'"]'));
      const imgs=chat.locator("[data-reply-text] img");
      await eventually("another reader sees the three pictures",async()=>await imgs.count()===3&&(await imgs.evaluateAll(els=>Promise.all(els.map(i=>i.decode().then(()=>i.naturalWidth,()=>0))))).every(w=>w===1));
      assert((await imgs.evaluateAll(els=>els.map(i=>new URL(i.src).pathname))).join()===hashes.map(h=>"/media/"+h).join(),"each from the media service by its address");
    } finally { await other.context.close(); }
  });

  // APP-128. Owner, 2026-12-04: "comment needs a hotkey".
  await test("c_turns_comment_on_and_off_and_is_a_letter_in_the_text",async()=>{
    const id=make([cell()]);
    await visit(id,async p=>{
      const cover='[data-frame-id="phone"] [data-frame-cover]', toggle=p.getByRole("button",{name:/^Comment/});
      await p.locator(cover).waitFor();
      const commenting=async()=>await p.locator(viewport+"[data-commenting]").count()===1&&await toggle.getAttribute("aria-pressed")==="true";
      const marking=async()=>await p.locator(layer).getAttribute("data-active")==="true";
      const text=()=>p.locator(col+" .cm-content").textContent();
      const d=await bounds(p,viewport), dx=Math.round(d.x+d.width-150), dy=Math.round(d.y+d.height-120);
      assert((await toggle.textContent()).replace(/\s+/g," ").trim()==="Comment C"&&await toggle.locator("kbd").textContent()==="C","the button says its key");
      // The key, with the focus on the page and in no field: on, and off again.
      await p.mouse.click(dx,dy+60);
      await p.keyboard.press("c");
      await eventually("C turns Comment on",commenting);
      await p.keyboard.press("c");
      await eventually("C again turns it off",async()=>!await commenting());
      // Escape leaves it, as by the button, and the reader is still on the note.
      await p.keyboard.press("c");
      await eventually("on again",commenting);
      await p.keyboard.press("Escape");
      await eventually("Escape leaves Comment",async()=>!await commenting());
      assert(new URL(p.url()).hash==="#/note/"+id,"still on the note");
      // With the marker on: Comment is on and the marker is off. A mark made first is the reader's to take back after.
      await marker(p).click();
      await draw(p,[[dx,dy],[dx+50,dy],[dx+100,dy]]);
      await eventually("a mark is kept",()=>keys(id).length===1);
      await p.keyboard.press("c");
      await eventually("C with the marker on: Comment on, the marker off",async()=>await commenting()&&!await marking());
      await p.keyboard.press("m");
      await eventually("M with Comment on: the marker on, Comment off",async()=>await marking()&&!await commenting());
      await p.keyboard.press("Escape");
      // In the note's text the key is a letter, and Comment does not change.
      await p.locator(col+" .cm-content").click({position:{x:60,y:8}});
      await p.keyboard.press("Control+End");
      await p.keyboard.type(" cccc");
      await eventually("the letters are typed",async()=>(await text()).includes(" cccc"));
      assert(!await commenting(),"Comment did not change while the letters were typed in the text");
      // In a field of the canvas, the same.
      await p.getByLabel("App route").click();
      await p.keyboard.type("c");
      assert(await p.getByLabel("App route").inputValue()==="c"&&!await commenting(),"in the route's field the key is a letter");
      await p.getByLabel("App route").fill("");
      // In a comment's own field, the same: the words keep their letters.
      await toggle.click();
      await p.mouse.click(dx,dy+40);
      await p.locator("[data-comment-draft] textarea").waitFor();
      await p.keyboard.type("cc");
      assert(await p.locator("[data-comment-draft] textarea").inputValue()==="cc"&&await commenting(),"in a comment's field the key is a letter and Comment stays on");
      await p.keyboard.press("Escape"); await p.keyboard.press("Escape");
      await eventually("Comment is left",async()=>!await commenting());
      // In a page in use the key is the page's.
      await take(p);
      await p.keyboard.press("c");
      await p.waitForTimeout(400);
      assert(!await commenting(),"a key pressed in a page in use does not reach the canvas");
      // The history is as it was: Ctrl+Z still takes back the mark.
      await p.mouse.click(dx,dy+60);
      await p.keyboard.press("Control+z");
      await eventually("the mark is taken back",()=>keys(id).length===0);
    });
  });

  // Owner, 2026-12-04: "make it so comments and marks can be \"resolved\"".
  await test("a_comment_and_a_mark_are_resolved_kept_and_opened_again",async()=>{
    const id=make([cell()]);
    const comment=()=>Object.entries(props(id)).filter(([k,v])=>k.startsWith("menger.comment.")&&v).map(([k,v])=>({...v,id:k.slice("menger.comment.".length)}))[0];
    const done=key=>{const v=props(id)["menger.resolved."+key.replace(/^menger\.ink\./,"")]; return v!=null&&v!==false;};
    await visit(id,async p=>{
      const art='[data-frame-id="phone"]', cover=art+" [data-frame-cover]", toggle=p.getByRole("button",{name:/^Comment/});
      const tool=name=>p.getByRole("button",{name,exact:true}), count=p.locator("[data-resolved-count]");
      const onDesk=key=>p.locator('[data-ink-surface="canvas"] polyline[data-ink="'+key+'"]'), onNote=key=>p.locator('[data-ink-surface="note"] polyline[data-ink="'+key+'"]');
      const button=frame(p).locator('[data-id="'+ticket+'"] [data-action="tickets.snooze"]');
      await openRow(p); await p.locator(cover).waitFor();
      const e=await (await still(button)).boundingBox();
      const cx=Math.round(e.x+e.width/2), cy=Math.round(e.y+e.height/2), rx=Math.round(e.width/2)+7, ry=Math.round(e.height/2)+7;
      // Three marks: a loop round a button, a line on the empty desk, a line over the note's text.
      await marker(p).click();
      const drawn=async pts=>{const before=keys(id); await draw(p,pts); let key; await eventually("the mark is kept",()=>!!(key=keys(id).find(k=>!before.includes(k)))); return key;};
      const loop=await drawn(Array.from({length:41},(_,i)=>[Math.round(cx+rx*Math.cos(i*Math.PI/20)),Math.round(cy+ry*Math.sin(i*Math.PI/20))]));
      const d=await bounds(p,viewport), n=await bounds(p,col);
      const dx=Math.round(d.x+d.width-150), dy=Math.round(d.y+d.height-120), nx=Math.round(n.x+60), ny=Math.round(n.y+220);
      const line=await drawn([[dx,dy],[dx+50,dy],[dx+100,dy]]);
      const words=await drawn([[nx,ny],[nx+50,ny],[nx+100,ny]]);
      await eventually("all three are drawn",async()=>await onDesk(loop).count()>0&&await onDesk(line).count()>0&&await onNote(words).count()>0);
      assert(await count.count()===0,"nothing is resolved, and the bar counts nothing");
      // A comment on the loop.
      await toggle.click();
      await p.mouse.click(cx,cy);
      await p.locator(art+" [data-comment-draft] textarea").waitFor();
      await p.keyboard.type("Move this"); await p.keyboard.press("Enter");
      await eventually("the comment names its marking",()=>comment()?.mark===loop.slice("menger.ink.".length));
      const c=comment(), pin=p.locator(art+' [data-comment="'+c.id+'"]');
      await pin.waitFor();
      await p.keyboard.press("Escape");
      // Its tick resolves it and the marking it is on: both are kept, neither is drawn.
      await (await inChat(p,pin)).getByRole("button",{name:"Resolve comment"}).click();
      await eventually("the comment and its marking are resolved",()=>done(c.id)&&done(loop));
      await eventually("neither is drawn",async()=>await pin.count()===0&&await onDesk(loop).count()===0&&await p.locator(art+" [data-comment-target]").count()===0);
      assert(comment()?.text==="Move this"&&keys(id).includes(loop),"both are still in the note");
      assert(Number.isFinite(props(id)["menger.resolved."+c.id].at),"the record says when");
      await eventually("the bar counts them",async()=>(await count.textContent()).trim()==="2 resolved");
      assert(await onDesk(line).count()>0&&await onNote(words).count()>0,"the open marks are still drawn");
      // The marker's Resolve: a press on a mark, on the desk and over the note's text.
      await marker(p).click();
      await tool("Resolve").click();
      await p.mouse.click(dx+50,dy);
      await eventually("the desk's line is resolved and not drawn",async()=>done(line)&&await onDesk(line).count()===0);
      await p.mouse.click(nx+50,ny);
      await eventually("the line over the text is resolved and not drawn",async()=>done(words)&&await onNote(words).count()===0);
      await eventually("four are counted",async()=>(await count.textContent()).trim()==="4 resolved");
      assert(keys(id).length===3,"no mark was erased by resolving it");
      // A press with Resolve where nothing is drawn does nothing, and the eraser does not meet a mark that is not drawn.
      await p.mouse.click(dx+50,dy);
      await tool("Erase").click();
      await p.mouse.click(dx+50,dy);
      await p.waitForTimeout(400);
      assert(keys(id).length===3&&done(line),"a resolved mark that is not shown is neither erased nor opened");
      await p.keyboard.press("Escape");
      // The count shows them, faint, each said to be resolved.
      await count.click();
      await eventually("the resolved are shown",async()=>await pin.getAttribute("data-resolved")===""&&await onDesk(loop).first().getAttribute("data-resolved")===""&&
        await onDesk(line).first().getAttribute("data-resolved")===""&&await onNote(words).first().getAttribute("data-resolved")==="");
      assert(await count.getAttribute("aria-pressed")==="true"&&(await (await inChat(p,pin)).locator("[data-comment-resolved]").textContent()).trim()==="resolved by owner","the opened pin says it is resolved, and by whom");
      near(Number(await onDesk(line).first().evaluate(l=>getComputedStyle(l).opacity)),.3,"a resolved mark is faint",.01);
      // Open again: the comment takes its marking with it.
      await (await inChat(p,pin)).getByRole("button",{name:"Open comment again"}).click();
      await eventually("the comment and its marking are open",async()=>!done(c.id)&&!done(loop)&&await pin.getAttribute("data-resolved")===null&&await onDesk(loop).first().getAttribute("data-resolved")===null);
      // And a mark, by a press with Resolve while the resolved are shown.
      await marker(p).click();
      await tool("Resolve").click();
      await p.mouse.click(dx+50,dy);
      await eventually("the desk's line is open again",async()=>!done(line)&&await onDesk(line).first().getAttribute("data-resolved")===null);
      await eventually("one is left",async()=>(await count.textContent()).trim()==="1 resolved");
      // A resolved mark that is shown is erased whole: what said it was resolved goes with it.
      await tool("Erase").click();
      await p.mouse.click(nx+50,ny);
      await confirmContent(p);
      await eventually("the mark and its resolution are gone",()=>!keys(id).includes(words)&&!done(words));
      await eventually("nothing is resolved: the count is gone",async()=>await count.count()===0);
      await p.keyboard.press("Escape");
      // Another writer, an agent, resolves by the same key and may say who and what was done.
      patch(id,{["menger.resolved."+c.id]:{at:Date.now(),by:"builder",say:"moved under the title"}});
      await eventually("the comment is not drawn and is counted",async()=>await pin.count()===0&&(await count.textContent()).trim()==="1 resolved");
      await count.click();
      await eventually("shown, it says who resolved it and what was done",async()=>await pin.count()===1&&(await (await inChat(p,pin)).locator("[data-comment-resolved]").textContent()).trim()==="resolved by builder: moved under the title");
      // Deleted, it takes its resolution with it.
      await (await inChat(p,pin)).getByRole("button",{name:"Delete comment"}).click();
      await confirmContent(p);
      await eventually("the comment and its resolution are gone",()=>!comment()&&!done(c.id));
    });
  });

  // APP-127. Owner, 2026-12-04: "need responses on comments".
  await test("a_comment_takes_responses_from_an_agent_and_from_readers_and_keeps_or_takes_them",async()=>{
    const id=make([cell()]);
    const cid="c0ffee00-0001", at0=Date.now()-600000;
    patch(id,{["menger.comment."+cid]:{text:"Move this",x:560,y:220,frame:null,at:at0}});
    const thread=()=>Object.entries(props(id)).filter(([k,v])=>k.startsWith("menger.reply.")&&v).map(([k,v])=>({...v,key:k})).sort((a,b)=>a.at-b.at);
    const same=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
    await visit(id,async p=>{
      const pin=p.locator('[data-comment="'+cid+'"]'), chat=p.locator('[data-comment-chat="'+cid+'"]'), said=chat.locator("[data-reply]"), field=chat.getByLabel("Respond");
      const words=l=>l.locator("[data-reply-text]").evaluateAll(els=>els.map(e=>{
        const text=e.textContent.trim(), notice=e.querySelector("[data-pill-reason]")?.textContent;
        if (text.startsWith("Filed as APP-123") && notice === "Ticket details unavailable here." && text.endsWith(notice)) return text.slice(0,-notice.length).trim();
        return text;
      }));
      await pin.waitFor();
      assert(await pin.locator("[data-reply-count]").count()===0,"a pin with no responses counts none");
      await pin.click(); await chat.waitFor();
      assert(await said.count()===0&&await field.count()===1,"opened with no responses, the chat shows the field alone");
      // An agent responds with one write, naming itself; the open page shows it without a reload.
      patch(id,{["menger.reply."+cid+".agent1"]:{text:"Filed as APP-123",at:at0+60000,by:"builder"}});
      await eventually("the agent's response is under the comment, said to be the builder's",async()=>
        await said.count()===1&&(await said.first().getAttribute("data-reply-by"))==="builder"&&(await said.first().textContent()).includes("Filed as APP-123")&&(await said.first().locator("i").textContent())==="builder"&&(await pin.locator("[data-reply-count]").textContent()).trim()==="1");
      assert(await p.evaluate(()=>performance.getEntriesByType("navigation").length)===1,"no reload");
      // The reader answers: enter keeps it, under the agent's, in the props under that comment.
      await field.click();
      await p.keyboard.type("Which of the two?");
      await p.keyboard.down("Shift"); await p.keyboard.press("Enter"); await p.keyboard.up("Shift");
      await p.keyboard.type("The upper one");
      assert(thread().length===1,"shift+enter is a new line and keeps nothing");
      await p.keyboard.press("Enter");
      await eventually("the reader's response is kept",()=>thread().length===2);
      const mine=thread()[1];
      assert(mine.key.startsWith("menger.reply."+cid+".")&&mine.text==="Which of the two?\nThe upper one"&&Number.isFinite(mine.at)&&mine.by==="owner","the record: its comment, the words, when, and the reader's name: "+JSON.stringify(mine));
      await eventually("it is under the agent's",async()=>same(await words(chat),["Filed as APP-123","Which of the two?\nThe upper one"]));
      assert(await field.inputValue()==="","the field is empty again");
      // Escape closes the chat and keeps nothing; the reader is still on the note, and the words wait in the field.
      await p.keyboard.type("not yet");
      await p.keyboard.press("Escape");
      await eventually("the chat is closed",async()=>await chat.count()===0);
      await p.waitForTimeout(300);
      assert(new URL(p.url()).hash==="#/note/"+id&&thread().length===2,"Escape kept nothing and left the note's page open");
      await pin.click(); await chat.waitFor();
      assert(await field.inputValue()==="not yet","the words typed are still in the field");
      await field.fill("");
      // Two readers at the same moment: both are kept, and each sees both.
      const other=await opened(id,"canvas-reader");
      try {
        const pin2=other.page.locator('[data-comment="'+cid+'"]'), chat2=other.page.locator('[data-comment-chat="'+cid+'"]'), field2=chat2.getByLabel("Respond");
        await pin2.click(); await chat2.waitFor();
        await field2.click(); await other.page.keyboard.type("From the second reader");
        await field.click(); await p.keyboard.type("From the first reader");
        await Promise.all([p.keyboard.press("Enter"),other.page.keyboard.press("Enter")]);
        await eventually("both are kept",()=>thread().length===4);
        // Each reader sees all four, oldest first, and each pin counts four.
        for (const [l,k] of [[chat,pin],[chat2,pin2]]) {
          await eventually("each reader sees both, oldest first",async()=>{const w=await words(l); return w.length===4&&w[0]==="Filed as APP-123"&&w.includes("From the first reader")&&w.includes("From the second reader")&&same(w,thread().map(t=>t.text));});
          assert((await k.locator("[data-reply-count]").textContent()).trim()==="4","the pin counts its responses");
        }
      } finally { await other.context.close(); }
      await checkMessageControls(chat,5);
      const responses=thread(), second=responses.find(t=>t.text==="From the second reader");
      const remaining=responses.filter(t=>t.key!==second.key);
      patch(id,{[second.key]:null});
      await eventually("a props write removes only the second reader's response",async()=>
        same(thread(),remaining) && same(await words(chat),remaining.map(t=>t.text)));
      // The props write leaves the reader's own send as their newest undoable action.
      await p.mouse.click(...await (async()=>{const d=await bounds(p,viewport); return [Math.round(d.x+d.width-150),Math.round(d.y+d.height-60)];})());
      await p.keyboard.press("Control+z");
      await eventually("the reader's own newest response is taken back",()=>same(thread(),remaining.filter(t=>t.text!=="From the first reader")));
      await p.keyboard.press("Control+Shift+z");
      await eventually("the reader's own response is put back",()=>same(thread(),remaining));
      // Resolved, the comment keeps its responses and shows them when the resolved are shown.
      await (await inChat(p,pin)).getByRole("button",{name:"Resolve comment"}).click();
      await eventually("the pin is not drawn",async()=>await pin.count()===0);
      assert(thread().length===3,"a resolved comment keeps its responses");
      await p.locator("[data-resolved-count]").click();
      await eventually("shown, its pin counts its responses",async()=>await pin.getAttribute("data-resolved")===""&&(await pin.locator("[data-reply-count]").textContent()).trim()==="3");
      await pin.click(); await chat.waitFor();
      assert(await said.count()===3,"opened, a resolved comment shows its responses");
      // Deleted, it takes them with it; taken back, they come back with it.
      const trigger=chat.locator("[data-chat-head]").getByLabel("Delete comment");
      const prompt=p.getByRole("alertdialog",{name:/this comment.*3 responses/});
      await trigger.click(); await prompt.waitFor();
      await p.keyboard.press("Escape"); await prompt.waitFor({state:"detached"});
      assert(await chat.isVisible() && same(thread(),remaining),"Escape keeps the resolved thread open with its responses");
      await trigger.click();
      await confirmContent(p);
      await eventually("no response is left in the note's props",()=>thread().length===0&&!Object.keys(props(id)).some(k=>k.startsWith("menger.reply.")||k.startsWith("menger.comment.")));
      await p.keyboard.press("Control+z");
      await eventually("the comment is back with its responses",()=>same(thread(),remaining)&&props(id)["menger.comment."+cid]?.text==="Move this");
      await p.keyboard.press("Control+Shift+z");
      await eventually("and gone again, all of it",()=>thread().length===0&&props(id)["menger.comment."+cid]==null);
    });
  });

  // APP-124. Owner, 2026-12-04: "give me ctrl z to undo comment and marks. also ctrl shift z to redo."
  await test("ctrl_z_takes_back_a_mark_or_a_comment_and_ctrl_shift_z_puts_it_back",async()=>{
    const id=make([cell()]);
    const comments=()=>Object.entries(props(id)).filter(([k,v])=>k.startsWith("menger.comment.")&&v).map(([k,v])=>({...v,id:k.slice("menger.comment.".length)}));
    const done=key=>{const v=props(id)["menger.resolved."+key.replace(/^menger\.ink\./,"")]; return v!=null&&v!==false;};
    const same=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
    await visit(id,async p=>{
      const art='[data-frame-id="phone"]', cover=art+" [data-frame-cover]", toggle=p.getByRole("button",{name:/^Comment/});
      const tool=name=>p.getByRole("button",{name,exact:true});
      const onDesk=key=>p.locator('[data-ink-surface="canvas"] polyline[data-ink="'+key+'"]');
      const button=frame(p).locator('[data-id="'+ticket+'"] [data-action="tickets.snooze"]');
      await openRow(p); await p.locator(cover).waitFor();
      const e=await (await still(button)).boundingBox();
      const cx=Math.round(e.x+e.width/2), cy=Math.round(e.y+e.height/2), rx=Math.round(e.width/2)+7, ry=Math.round(e.height/2)+7;
      const drawn=async pts=>{const before=keys(id); await draw(p,pts); let key; await eventually("the mark is kept",()=>!!(key=keys(id).find(k=>!before.includes(k)))); return key;};
      // With nothing done on the canvas, the marker's Undo has nothing to take back.
      await marker(p).click();
      assert(await tool("Undo").isDisabled(),"Undo is off before anything is done");
      // A loop, then a comment on it.
      const loop=await drawn(Array.from({length:41},(_,i)=>[Math.round(cx+rx*Math.cos(i*Math.PI/20)),Math.round(cy+ry*Math.sin(i*Math.PI/20))]));
      const loopWas=props(id)[loop];
      await eventually("Undo is on once a mark is the reader's",async()=>!(await tool("Undo").isDisabled()));
      await toggle.click();
      await p.mouse.click(cx,cy);
      await p.locator(art+" [data-comment-draft] textarea").waitFor();
      await p.keyboard.type("Move this"); await p.keyboard.press("Enter");
      await eventually("the comment is kept, on its marking",()=>comments()[0]?.mark===loop.slice("menger.ink.".length));
      const c=comments()[0], pin=p.locator(art+' [data-comment="'+c.id+'"]');
      await still(pin);
      const pinWas=await pin.boundingBox();
      await p.keyboard.press("Escape");
      // Ctrl+Z twice: the comment goes first, then the loop.
      await p.keyboard.press("Control+z");
      await eventually("the comment is taken back",async()=>comments().length===0&&await pin.count()===0);
      assert(same(props(id)[loop],loopWas)&&await onDesk(loop).count()>0,"the loop is still there after one press");
      await p.keyboard.press("Control+z");
      await eventually("the loop is taken back",async()=>keys(id).length===0&&await onDesk(loop).count()===0);
      // A third press has nothing to take back.
      await p.keyboard.press("Control+z");
      // Ctrl+Shift+Z twice: the loop, then the comment, each as it was and where it was.
      await p.keyboard.press("Control+Shift+z");
      await eventually("the loop is back, the same mark",async()=>same(props(id)[loop],loopWas)&&await onDesk(loop).count()>0);
      assert(comments().length===0,"the comment is not back yet");
      await p.keyboard.press("Control+Shift+z");
      await eventually("the comment is back, the same comment",()=>same(comments(),[c]));
      await still(pin);
      const pinNow=await pin.boundingBox();
      near(pinNow.x,pinWas.x,"the pin is where it was, across",1); near(pinNow.y,pinWas.y,"the pin is where it was, down",1);
      // Both at once, the keys pressed before the first write is back: taken in order, none lost.
      await p.keyboard.press("Control+z"); await p.keyboard.press("Control+z");
      await eventually("both are taken back",()=>comments().length===0&&keys(id).length===0);
      await p.keyboard.press("Control+y"); await p.keyboard.press("Meta+Shift+z");
      await eventually("both are back: Ctrl+Y and Cmd+Shift+Z put back too",()=>same(comments(),[c])&&same(props(id)[loop],loopWas));
      // A new act empties what could be put back.
      await p.keyboard.press("Meta+z");
      await eventually("Cmd+Z takes back the comment",()=>comments().length===0);
      await marker(p).click();
      const d=await bounds(p,viewport), dx=Math.round(d.x+d.width-150), dy=Math.round(d.y+d.height-120);
      const line=await drawn([[dx,dy],[dx+50,dy],[dx+100,dy]]);
      const lineWas=props(id)[line];
      await p.keyboard.press("Control+Shift+z");
      await p.waitForTimeout(500);
      assert(comments().length===0&&keys(id).length===2,"after a new mark, nothing is put back");
      // An erased mark is back, the same mark.
      await tool("Erase").click();
      await p.mouse.click(dx+50,dy);
      await confirmContent(p);
      await eventually("the line is erased",()=>!keys(id).includes(line));
      await p.keyboard.press("Control+z");
      await eventually("the erased line is back",async()=>same(props(id)[line],lineWas)&&await onDesk(line).count()>0);
      await p.keyboard.press("Control+Shift+z");
      await eventually("and erased again",()=>!keys(id).includes(line));
      await p.keyboard.press("Control+z");
      await eventually("and back",()=>same(props(id)[line],lineWas));
      // A resolution made, taken back, made again.
      await tool("Resolve").click();
      await p.mouse.click(dx+50,dy);
      await eventually("the line is resolved",()=>done(line));
      const resolvedWas=props(id)["menger.resolved."+line.slice("menger.ink.".length)];
      await p.keyboard.press("Control+z");
      await eventually("the resolution is taken back: the line is drawn",async()=>!done(line)&&await onDesk(line).count()>0);
      await p.keyboard.press("Control+Shift+z");
      await eventually("the resolution is back as it was",()=>same(props(id)["menger.resolved."+line.slice("menger.ink.".length)],resolvedWas));
      // A resolved mark that is erased comes back resolved.
      await p.locator("[data-resolved-count]").click();
      await tool("Erase").click();
      await p.mouse.click(dx+50,dy);
      await confirmContent(p);
      await eventually("the resolved line and its resolution are erased",()=>!keys(id).includes(line)&&!done(line));
      await p.keyboard.press("Control+z");
      await eventually("it is back, resolved",()=>same(props(id)[line],lineWas)&&same(props(id)["menger.resolved."+line.slice("menger.ink.".length)],resolvedWas));
      // The marker's Undo does what the key does: it takes back the newest act left, the resolution.
      await p.locator("[data-resolved-count]").click();
      await tool("Undo").click();
      await eventually("Undo takes back the resolution",()=>!done(line)&&keys(id).includes(line));
      await p.keyboard.press("Escape");
      // A deleted comment is back, the same comment.
      await toggle.click();
      await p.mouse.click(cx,cy);
      await p.locator(art+" [data-comment-draft] textarea").waitFor();
      await p.keyboard.type("And this"); await p.keyboard.press("Enter");
      await eventually("a second comment is kept",()=>comments().length===1);
      await p.keyboard.press("Escape");
      const c2=comments()[0], pin2=p.locator(art+' [data-comment="'+c2.id+'"]');
      await (await inChat(p,pin2)).getByRole("button",{name:"Delete comment"}).click();
      await confirmContent(p);
      await eventually("it is deleted",()=>comments().length===0);
      await p.keyboard.press("Control+z");
      await eventually("the deleted comment is back",()=>same(comments(),[c2]));
      // Resolved by its tick, with its marking; one press takes both back.
      await (await inChat(p,pin2)).getByRole("button",{name:"Resolve comment"}).click();
      await eventually("the comment and its marking are resolved",()=>done(c2.id)&&done(loop));
      await p.keyboard.press("Control+z");
      await eventually("both are open again",()=>!done(c2.id)&&!done(loop));
    });
  });

  await test("ctrl_z_in_the_note_s_text_is_the_text_s_and_another_reader_s_mark_stays",async()=>{
    const id=make([cell()]);
    await visit(id,async p=>{
      const text=()=>p.locator(col+" .cm-content").textContent();
      const d=await bounds(p,viewport), dx=Math.round(d.x+d.width-150), dy=Math.round(d.y+d.height-120);
      // The reader has done nothing on the canvas: off the text, Ctrl+Z is still the text's (EDITOR-26).
      await p.locator(col+" .cm-content").click({position:{x:60,y:8}});
      await p.keyboard.press("Control+End");
      await p.keyboard.type(" Firstword");
      await eventually("the words are in the text",async()=>(await text()).includes("Firstword"));
      await p.waitForTimeout(700);
      await p.mouse.click(dx,dy+60);
      await p.keyboard.press("Control+z");
      await eventually("with nothing done on the canvas, the text's last edit is undone from the desk",async()=>!(await text()).includes("Firstword"));
      // A mark of the reader's own.
      await marker(p).click();
      await draw(p,[[dx,dy],[dx+50,dy],[dx+100,dy]]);
      await eventually("the mark is kept",()=>keys(id).length===1);
      const [mine]=keys(id);
      await p.keyboard.press("Escape");
      // The caret in the note's text: the keys are the text's, and nothing on the canvas changes.
      await p.locator(col+" .cm-content").click({position:{x:60,y:8}});
      await p.keyboard.press("Control+End");
      await p.keyboard.type(" Secondword");
      await eventually("the words are in the text",async()=>(await text()).includes("Secondword"));
      await p.keyboard.press("Control+z");
      await eventually("the text's last edit is undone",async()=>!(await text()).includes("Secondword"));
      await p.keyboard.press("Control+Shift+z");
      await eventually("and redone",async()=>(await text()).includes("Secondword"));
      await p.waitForTimeout(400);
      assert(keys(id).length===1&&keys(id)[0]===mine,"the mark is untouched by the text's undo and redo");
      // In a field of the canvas, the keys are the field's.
      await p.getByLabel("App route").click();
      await p.keyboard.type("#/que");
      await p.keyboard.press("Control+z");
      await p.waitForTimeout(400);
      assert(keys(id).length===1,"Ctrl+Z in the route's field takes back no mark");
      await p.getByLabel("App route").fill("");
      // Another reader draws a newer mark.
      const other=await opened(id,"canvas-reader");
      try {
        await marker(other.page).click();
        await draw(other.page,[[dx,dy-60],[dx+50,dy-60],[dx+100,dy-60]]);
        await eventually("the other reader's mark is kept",()=>keys(id).length===2);
        const theirs=keys(id).find(k=>k!==mine);
        await eventually("this reader sees it",async()=>await p.locator('[data-ink-surface="canvas"] polyline[data-ink="'+theirs+'"]').count()>0);
        // A press on the desk takes the caret out of the field; Ctrl+Z takes back this reader's own mark, not the newest.
        await p.mouse.click(dx,dy+60);
        await p.keyboard.press("Control+z");
        await eventually("this reader's own mark is taken back",()=>!keys(id).includes(mine));
        await p.keyboard.press("Control+z");
        await p.waitForTimeout(500);
        assert(same(keys(id),[theirs]),"the other reader's mark stays, however often the key is pressed");
        assert((await text()).includes("Secondword"),"and the text is not undone from the desk once the reader has acted on the canvas");
        await p.keyboard.press("Control+Shift+z");
        await eventually("this reader's mark is put back",()=>keys(id).includes(mine)&&keys(id).includes(theirs));
      } finally { await other.context.close(); }
    });
    function same(a,b){return JSON.stringify(a)===JSON.stringify(b);}
  });

  await test("the_marker_s_tools_float_over_the_desk_beside_the_live_pages_bar_or_under_it",async()=>{
    const id=make([cell()]);
    await visit(id,async p=>{
      const tools="[data-marker-tools]", form=viewport+" form";
      await p.locator(tools).waitFor();
      // The component's own rule, on the width it measures (the box inside its border).
      const read=async()=>({t:await bounds(p,tools),f:await bounds(p,form),v:await bounds(p,viewport),inner:await p.locator(tools).evaluate(el=>el.clientWidth)});
      const fits=({inner,f,v})=>f.x+f.width+8+inner<=v.x+v.width-10;
      const beside=({t,f})=>Math.abs(t.x-(f.x+f.width+8))<=2&&Math.abs(t.y-f.y)<=2;
      const below=({t,f,v})=>Math.abs(t.y-(f.y+f.height+6))<=2&&Math.abs(t.x-(v.x+10))<=2;
      let last;
      const settle=async(what,ok)=>eventually(what,async()=>ok(last=await read())).catch(e=>{throw Error(e.message+": "+JSON.stringify(last));});
      await settle("beside the bar where they fit",s=>fits(s)&&beside(s));
      const {t,v}=last;
      assert(t.x>=v.x&&t.x+t.width<=v.x+v.width&&t.y>=v.y&&t.y+t.height<=v.y+v.height,"the tools are over the desk, not above it: "+JSON.stringify(last));
      // The section that holds them covers the page and takes no pointer: the desk under it still pans,
      await frame(p).locator('[data-id="'+ticket+'"]').waitFor();
      const art='[data-frame-id="phone"]', a0=await bounds(p,art);
      await drag(p,v.x+v.width-60,t.y+t.height+80,-50,0);
      await eventually("a drag on the desk below the tools pans it",async()=>Math.abs((await bounds(p,art)).x-(a0.x-50))<1);
      // and the tools themselves take it. With the marker on they are at their widest.
      await marker(p).click();
      await eventually("Marker turns on from the floating tools",async()=>await p.locator(layer).getAttribute("data-active")==="true");
      await p.waitForTimeout(300);
      const wide=await read(), row=wide.t.height;
      assert(beside(wide)||below(wide),"with the marker on the tools are beside the bar or under it: "+JSON.stringify(wide));
      // Narrower: beside the bar they stay one row and inside the desk; once they no longer fit, under it.
      let under=below(wide);
      for (const width of [1300,1200,1100,1000,920,840]) {
        await p.setViewportSize({width,height:960});
        await p.waitForTimeout(350);
        const s=await read();
        assert(s.t.x>=s.v.x&&s.t.x+s.t.width<=s.v.x+s.v.width+1,"at "+width+" px the tools are inside the desk: "+JSON.stringify(s));
        if (below(s)) { under=true; continue; }
        assert(beside(s),"at "+width+" px the tools are beside the bar or under it: "+JSON.stringify(s));
        assert(s.t.height<=row+1,"at "+width+" px the tools beside the bar are one row, not squeezed: "+JSON.stringify(s)+" against "+row);
      }
      assert(under,"no width down to 840 px put the tools under the bar: "+JSON.stringify(await read()));
    });
  });

  await test("phone_queue_and_marker_off_make_a_real_write",async()=>{
    const id=make([cell()]);
    await visit(id,async p=>{
      const f=frame(p), row=f.locator('[data-id="'+ticket+'"]');
      await row.waitFor();
      const native=await row.evaluate(e=>({w:e.ownerDocument.defaultView.innerWidth,h:e.ownerDocument.defaultView.innerHeight,
        bar:e.ownerDocument.querySelector(".app-top").getBoundingClientRect().bottom}));
      assert(native.w===390 && native.h===844,"native phone viewport");
      near(native.bar,844,"bottom navigation reaches the foot of the screen");
      await marker(p).click(); await p.keyboard.press("m");
      assert(await p.locator(layer).getAttribute("data-active")==="false","marker off");
      await take(p);
      await row.locator('[data-action="open"]').click();
      await row.locator('[data-action="tickets.snooze"]').click();
      await eventually("real server snooze",()=>sy("tickets","queued","--id",ticket).some(r=>r.entry?.snoozed_until_unix> Date.now()/1000));
    });
  });

  await test("framed_app_keeps_its_global_controls",async()=>{
    const id=make([cell()]);
    await visit(id,async p=>{
      const f=frame(p),row=f.locator('[data-id="'+ticket+'"]');
      await row.waitFor();
      await take(p);
      // The right click is the application's one handler's: its menu opens over the whole page, not in the frame.
      await row.click({button:"right"});
      await p.locator("[data-ticket-menu]").waitFor();
      assert(await f.locator("[data-ticket-menu]").count()===0,"no menu of the frame's own");
      await p.keyboard.press("Escape");
      await row.locator("a").focus();
      await p.keyboard.press("Control+k");await f.locator("[data-palette-input]").waitFor();await p.keyboard.press("Escape");
      await f.getByRole("button",{name:"Follow agent"}).evaluate(b=>b.click());
      await f.getByLabel("Agent name or principal").waitFor();
      await f.locator("body").evaluate(el=>{
        const image=new Image();image.src="/app/icon-192.png";image.alt="Frame image";
        const block=document.createElement("div");block.dataset.zoomable="";block.append(image);el.append(block);image.click();
      });
      await f.getByRole("dialog",{name:"Frame image"}).waitFor();
      await f.locator("dialog [data-action=close]").evaluate(b=>b.click());
      await row.locator("a").focus();await p.keyboard.press("Control+e");
      await eventually("studio opened inside its own frame",()=>p.locator("[data-frame-id] iframe").evaluate(e=>e.contentWindow.location.hash.startsWith("#/studio/page/")));
    });
  });

  // Owner, 2026-12-06: "a single right click handler across the entire application. everywhere. including
  // inside any canvas". A right click on a ticket in a canvas page — in use, or under its cover — opens one
  // menu, the top page's, at the pointer; the frame's own never opens, and its Open opens in the frame.
  await test("a_right_click_in_a_canvas_page_is_the_application_s_one_menu",async()=>{
    const id=make([cell()],0.5);
    await visit(id,async p=>{
      const f=frame(p),row=f.locator('[data-id="'+ticket+'"]');
      await row.waitFor();
      const menu=p.locator("[data-ticket-menu]");
      const hash=()=>p.locator('[data-frame-id="phone"] iframe').evaluate(e=>e.contentWindow.location.hash);
      // Under the cover: the page beneath it.
      const r=await row.boundingBox();
      await p.mouse.click(r.x+r.width/2,r.y+r.height/2,{button:"right"});
      await menu.waitFor();
      assert(await menu.getAttribute("data-for")===ticket,"the menu is the ticket's under the cover: "+await menu.getAttribute("data-for"));
      assert(await f.locator("[data-ticket-menu]").count()===0,"no menu of the frame's own");
      const m=await menu.boundingBox();
      near(m.x,r.x+r.width/2,"the menu is at the pointer (x), through the canvas's scale",2);
      near(m.y,r.y+r.height/2,"the menu is at the pointer (y), through the canvas's scale",2);
      await p.keyboard.press("Escape");
      await eventually("Escape closes it",async()=>await menu.count()===0);
      // In use: the same one menu; Open opens in the page, and the note stays.
      await take(p);
      const top=await p.evaluate(()=>location.hash);
      await row.click({button:"right"});
      await menu.waitFor();
      assert(await f.locator("[data-ticket-menu]").count()===0,"no menu of the frame's own, in use");
      await menu.locator('[data-menu-item="open"]').click();
      await eventually("Open opens in the canvas page",async()=>(await hash()).includes(ticket) || /#\/t\//.test(await hash()));
      assert(await p.evaluate(()=>location.hash)===top,"the note's page stays where it was");
      assert(await menu.count()===0,"Open closes the menu");
    });
  });

  await test("pan_and_zoom_about_pointer_leave_text_still",async()=>{
    const id=make([cell()]);
    await visit(id,async p=>{
      const selector='[data-frame-id="phone"]', before=await bounds(p,selector), text=await bounds(p,col+" .sheet");
      await pan(p);
      await eventually("200 pixel pan",async()=>Math.abs((await bounds(p,selector)).x-before.x-200)<.5);
      const moved=await bounds(p,selector), c=await bounds(p,viewport);
      const x=c.x+100,y=c.y+70;
      await zoom(p,x,y,240);
      await eventually("half zoom",async()=>Math.abs((await bounds(p,selector)).width-before.width/2)<.5);
      const after=await bounds(p,selector), afterText=await bounds(p,col+" .sheet");
      near(after.x,x+(moved.x-x)/2,"pointer x");near(after.y,y+(moved.y-y)/2,"pointer y");
      near(afterText.x,text.x,"text x");near(afterText.y,text.y,"text y");
    });
  });

  await test("two_readers_move_resize_reload_open_and_remove_a_frame",async()=>{
    const id=make([cell(),cell("#/board",9000,0,"far")]);
    await visit(id,async p=>{
      const other=await opened(id,"canvas-reader");
      try {
        const handle='[data-frame-id="phone"] header', h=await bounds(p,handle);
        await drag(p,h.x+20,h.y+8,52,35);
        await eventually("move echoed to reader",async()=>Math.abs((await bounds(other.page,handle)).x-h.x-52)<.5);
        assert(await p.locator('[data-frame-id=far] iframe').count()===0,"distant page unloaded");
        const frameEl=p.locator('[data-frame-id=phone]');
        const size=frameEl.getByLabel("Frame size");
        for (const [i,w,h] of [[1,768,1024],[2,1280,800],[0,390,844]]) {
          await size.selectOption(String(i));
          await eventually("size "+w,async()=>await frameEl.locator("iframe").evaluate((e,[w,h])=>e.contentWindow.innerWidth===w && e.contentWindow.innerHeight===h,[w,h]));
        }
        const prev=await frameEl.locator("iframe").evaluate(e=>e.contentWindow.performance.timeOrigin);
        await frameEl.getByLabel("Reload page").click();
        await eventually("frame reloaded",async()=>await frameEl.locator("iframe").evaluate((e,n)=>e.contentDocument.readyState==="complete" && e.contentWindow.performance.timeOrigin!==n,prev));
        const popup=other.context.waitForEvent("page");
        await other.page.locator('[data-frame-id=phone]').getByLabel("Open in tab").click();
        const tab=await popup; await tab.waitForURL("**/app/#/queue"); await tab.close();
        await frameEl.getByLabel("Remove frame").click();
        await confirmContent(p);
        await other.page.locator('[data-frame-id=phone]').waitFor({state:"detached"});
        await p.keyboard.press("Control+z");
        await other.page.locator('[data-frame-id=phone] iframe[title="#/queue"]').waitFor();
        await p.keyboard.press("Control+Shift+z");
        await other.page.locator('[data-frame-id=phone]').waitFor({state:"detached"});
        await p.getByLabel("App route").fill("#/search"); await p.getByRole("button",{name:"Add page"}).click();
        await other.page.locator('iframe[title="#/search"]').waitFor();
      } finally {await other.context.close();}
    });
  });

  await test("live_pages_reconnects_to_frame_edits_and_ink_without_moving_the_view",async()=>{
    const id=make([cell()]);
    const reader=await opened(id,"canvas-reader");
    try {
      const p=reader.page, frameSel='[data-frame-id="phone"] iframe';
      await frame(p).locator("[data-surface=queue-page]").waitFor();
      await pan(p);
      const before=await bounds(p,frameSel), documentTime=await p.evaluate(()=>performance.timeOrigin);
      await reader.context.setOffline(true);
      for(const f of p.frames()) await f.evaluate(()=>window.__pages?.sockets.forEach(s=>s.close()));
      await visit(id,async other=>{
        await other.locator('[data-frame-id="phone"]').getByLabel("Frame size").selectOption("1");
        const r=await bounds(other,viewport);
        await marker(other).click();await draw(other,[[r.x-18,r.y+130],[r.x+19,r.y+153]]);
        await eventually("frame and stroke kept",()=>props(id)["menger.canvas.frame.phone"]?.w===768 && keys(id).length===1);
      });
      await reader.context.setOffline(false);
      await eventually("reconnected to the frame edit",async()=>Math.abs((await bounds(p,frameSel)).width-768)<.5);
      await eventually("sees both halves after reconnect",async()=>await p.locator("[data-ink]").count()===2);
      const after=await bounds(p,frameSel);
      near(after.x,before.x,"reader pan retained");
      assert(await p.evaluate(()=>performance.timeOrigin)===documentTime,"same note document after reconnect");
      patch(id,{[keys(id)[0]]:null});
      await eventually("still watching",async()=>await p.locator("[data-ink]").count()===0);
    } finally {await reader.context.close();}
  });

  await test("nested_canvas_stays_guarded_and_a_narrow_window_opens_the_desk",async()=>{
    const id=make();
    const f=cell("#/note/"+id); f.w=1024;
    patch(id,{"menger.canvas":desk([f])});
    await visit(id,async p=>{
      const nested=frame(p);
      await nested.getByText("Pages are not drawn inside a page.").waitFor();
      assert(await nested.locator("[data-frame-id]").count()===0,"no nested page frames");
      const inner=sy("notes","create","--title","Framed note","--body","inside").find(e=>e.note).note.id;
      await nested.locator("body").evaluate((el,id)=>el.ownerDocument.defaultView.location.hash="#/note/"+id,inner);
      await nested.locator('[data-surface=editor-screen][data-ticket="'+inner+'"]').waitFor();
      assert(await p.evaluate(()=>localStorage.getItem("menger.editor.last"))==="note:"+id,"framed navigation preserves the outer last note");
      await p.setViewportSize({width:390,height:844});
      await p.locator(col+" .cm-content").waitFor();
      await p.getByRole("tab",{name:"Live pages"}).click();
      await p.locator(viewport).waitFor();
      await nested.locator('[data-surface=editor-screen][data-ticket="'+inner+'"]').waitFor();
      assert(await p.locator("[data-frame-id]").count()===1,"the phone keeps the live page and its navigation");
    });
  });

  await test("another_origin_cannot_embed_the_app",async()=>{
    // Another port on the same host keeps the real login cookie eligible.
    const foreign=http.createServer((_req,res)=>{res.setHeader("content-type","text/html");res.end('<iframe src="'+server.origin+'/app/#/queue"></iframe>');});
    await new Promise(resolve=>foreign.listen(0,"127.0.0.1",resolve));
    const {page,context}=await openPage("#/queue");
    try {
      await page.locator("[data-surface=queue-page]").waitFor();
      const blocked=[], resources=[];
      page.on("console",m=>{if (/frame-ancestors|content security policy|x-frame-options/i.test(m.text())) blocked.push(m.text());});
      page.on("requestfailed",req=>{if(req.url().startsWith(server.origin+"/app/") && /csp|frame|blocked.by.response/i.test(req.failure()?.errorText??"")) blocked.push(req.failure().errorText);});
      page.on("request",req=>{if(req.url().startsWith(server.origin+"/app/") && req.resourceType()==="script") resources.push(req.url());});
      const r=await context.request.get(server.origin+"/app/");
      await page.goto("http://127.0.0.1:"+foreign.address().port+"/",{waitUntil:"domcontentloaded"});

      assert(r.status()===200 && r.headers()["content-security-policy"].includes("frame-ancestors 'self'"),"signed-in app response");
      await eventually("browser refused embedding",()=>blocked.length>0 || page.frames().some(f=>/chrome-error:|about:(neterror|blankblocked)/.test(f.url())));
      assert(resources.length===0,"the refused frame never loads the app runtime");
      console.log("foreign frame refusal",blocked[0]??page.frames().at(-1)?.url());
    } finally {await context.close();await new Promise(resolve=>foreign.close(resolve));}
  });
  // Walk the rendered polylines, including every SVG transform and live viewport position.
  const geometry=p=>p.locator(layer).evaluate(svg=>{
    const screen=(el,x,y)=>{const pt=new DOMPoint(x,y).matrixTransform(el.getScreenCTM());return [pt.x,pt.y];};
    const result={};
    for (const s of ["note","canvas"]) {
      // The note's ink is a nested SVG of the marker's layer; the desk's is drawn by the canvas, in the desk's own stack.
      const outer=s==="note" ? svg.querySelector('[data-ink-surface="note"]') : document.querySelector('[data-canvas-world] [data-ink-surface="canvas"]'), line=outer?.querySelector("polyline");
      if(!line) return null;
      const runs=[...outer.querySelectorAll("polyline")].map(l=>[...l.points].map(pt=>screen(l,pt.x,pt.y)));
      const points=runs.flat();
      const clip=outer.querySelector("clipPath rect");
      const x=Number(clip.getAttribute("x")),y=Number(clip.getAttribute("y")),w=Number(clip.getAttribute("width")),h=Number(clip.getAttribute("height"));
      // Nested SVG getBoundingClientRect() encloses its graphics in Chromium.
      // Its clipping viewport is the specified rectangle in its parent SVG space.
      let view, held;
      if (s==="note") {
        const corner=screen(svg,outer.x.baseVal.value,outer.y.baseVal.value);
        const end=screen(svg,outer.x.baseVal.value+outer.width.baseVal.value,outer.y.baseVal.value+outer.height.baseVal.value);
        view=[...corner,...end]; held=getComputedStyle(outer).overflow==="hidden";
      } else {
        // The desk clips its own stack.
        const desk=outer.closest("[data-canvas-view]"), r=desk.getBoundingClientRect();
        view=[r.left,r.top,r.right,r.bottom]; held=["clip","hidden"].includes(getComputedStyle(desk).overflow);
      }
      result[s]={points,runs, clip:[screen(line,x,y),screen(line,x+w,y+h)],viewport:view,
        clipped:line.getAttribute("clip-path")==="url(#"+clip.parentNode.id+")" && held};
    }
    return result;
  });
  function intersections(points,x) {
    const out=[];
    for(let i=1;i<points.length;i++) {
      const [ax,ay]=points[i-1], [bx,by]=points[i];
      if ((ax<x)===(bx<x)) continue;
      const dx=bx-ax,dy=by-ay,n=Math.hypot(dx,dy);
      out.push([x,ay+(x-ax)*dy/dx,dx/n,dy/n]);
    }
    return out;
  }
  function checkSeam(g,dx=0,dy=0) {
    const nx=g.note.clip[1][0], cx=g.canvas.clip[0][0];
    const cuts=(s,x)=>g[s].runs.flatMap(path=>intersections(path,x)).sort((a,b)=>a[1]-b[1]);
    const a=cuts("note",nx), b=cuts("canvas",cx);
    assert(a.length===2 && b.length===2,"two crossings per clip");
    for(let i=0;i<2;i++) {
      near(a[i][0],b[i][0]-dx,"crossing x");near(a[i][1],b[i][1]+dy,"crossing y");
      near(a[i][2],b[i][2],"tangent x",.005);near(a[i][3],b[i][3],"tangent y",.005);
    }
    return a;
  }
  await test("circle_crossings_and_tangents_before_and_after_pan_and_scroll",async()=>{
    const example=sy("notes","create","--title","Navigation notes","--body","Review the current page and its navigation.").find(e=>e.note).note.id;
    const routes=["#/queue","#/board","#/ticket/"+ticket,"#/","#/note/"+example,"#/search","#/new"];
    const frames=routes.map((route,i)=>cell(route,26+i*424,96,i===1?"board":"phone"+(i||"")));
    const id=make(frames,.67);
    assert(props(id)["menger.canvas"].frames.every(f=>f.w===390 && f.h===844),"seven phone viewports");
    await visit(id,async p=>{
      await frame(p).locator("[data-surface=queue-page]").waitFor();
      await frame(p,"board").locator("[data-board]").waitFor();
      const c=await bounds(p,viewport), x=c.x,y=c.y+280,r=107;
      const circle=Array.from({length:81},(_,i)=>[x+r*Math.cos(i*Math.PI/40),y+r*Math.sin(i*Math.PI/40)]);
      await marker(p).click();await draw(p,circle);
      await eventually("both persisted halves rendered",async()=>!!await geometry(p));
      const first=await geometry(p);
      const saved=props(id), stroke=saved[keys(id)[0]];
      assert(Array.isArray(stroke) && stroke[1] && typeof stroke[2]==="string" && typeof stroke[3]==="string","both compact parts and a text anchor");
      for(const side of ["note","canvas"]) {
        const pts=first[side].points;
        assert(pts.length<circle.length/2,"each surface keeps a simplified arc");
        assert(pts.every(([a]) => side==="note" ? a<x+40 : a>x-40),"no foreign arc stored");
      }
      near(first.note.clip[1][0],first.canvas.clip[0][0],"capture edges meet",.05);
      near(first.note.clip[1][0],x,"edge follows the divider");
      const crossings=checkSeam(first);
      const png=await p.screenshot();
      const seam=await p.evaluate(async({png,x,y})=>{
        const image=new Image(); image.src="data:image/png;base64,"+png; await image.decode();
        const cv=document.createElement("canvas");cv.width=image.width;cv.height=image.height;
        const ctx=cv.getContext("2d");ctx.drawImage(image,0,0);
        const rgb=(x,y)=>[...ctx.getImageData(x,y,1,1).data].slice(0,3);
        const pen=getComputedStyle(document.querySelector("[data-ink]")).stroke;
        ctx.fillStyle=pen;ctx.fillRect(0,0,1,1);
        return {pen:rgb(0,0),pixels:Array.from({length:5},(_,i)=>rgb(Math.floor(x)-2+i,Math.floor(y)))};
      },{png:png.toString("base64"),x,y:crossings[0][1]});
      assert(seam.pixels.every(pixel=>pixel.every((ch,i)=>Math.abs(ch-seam.pen[i])<=2)),"solid pixels through seam: "+JSON.stringify(seam));
      console.log("crossings",JSON.stringify(crossings));
      if(process.env.PAGES_SHOTS) await p.screenshot({path:path.join(process.env.PAGES_SHOTS,"pass2-canvas-"+p.context().browser().browserType().name()+".png")});
      await p.keyboard.press("m"); await pan(p);
      await p.locator(col).evaluate(el=>{el.scrollTop+=100;});
      await eventually("independent ink transforms",async()=>{
        const g=await geometry(p);
        return Math.abs(g.canvas.points[0][0]-first.canvas.points[0][0]-200)<.5 &&
          Math.abs(g.note.points[0][1]-first.note.points[0][1]+100)<.5;
      });
      const moved=await geometry(p);
      near(moved.canvas.clip[0][0],x+200,"captured canvas clip moved");
      near(moved.note.clip[1][0],x,"note clip x");
      for(const side of ["note","canvas"]) {
        assert(moved[side].clipped,"kept clip and present viewport clip");
        for(let i=0;i<first[side].points.length;i++) {
          near(moved[side].points[i][0],first[side].points[i][0]+(side==="canvas"?200:0),"every point x");
          near(moved[side].points[i][1],first[side].points[i][1]-(side==="note"?100:0),"every point y");
        }
      }
      near(moved.note.viewport[2],moved.canvas.viewport[0],"surface viewports meet");
      console.log("crossings after movement",JSON.stringify(checkSeam(moved,200,-100)));
      const hits=await p.locator(layer).evaluate((svg,{x,y,r})=>{
        // Ask the browser's hit tester about the painted strokes, including both clips.
        const lines=Array.from(document.querySelectorAll("polyline[data-ink]"));
        for(const line of lines) line.style.pointerEvents="visibleStroke";
        const at=(px,py)=>document.elementsFromPoint(px,py).filter(el=>lines.includes(el)).map(el=>el.closest("[data-ink-surface]").dataset.inkSurface);
        try {return [at(x-r,y-100),at(x+r,y-100),at(x+200+r,y),at(x+200-r,y)];}
        finally {for(const line of lines) line.style.removeProperty("pointer-events");}
      },{x,y,r});
      assert(JSON.stringify(hits)===JSON.stringify([["note"],[],["canvas"],[]]),"only the owned arcs are painted: "+JSON.stringify(hits));
    });
  });
  await test("half_zoom_draws_under_pointer_and_scales_with_frame",async()=>{
    const id=make([cell()],.5);
    await visit(id,async p=>{
      const f=await bounds(p,"[data-frame-id=phone] iframe");
      const points=[[f.x+35,f.y+50],[f.x+80,f.y+75]].map(p=>p.map(Math.round));
      await marker(p).click();await p.getByLabel("Blue",{exact:true}).click();
      await p.getByLabel("Marker width").selectOption({label:"Broad"});
      await p.mouse.move(...points[0]);await p.mouse.down();await p.mouse.move(...points[1]);
      const ends=l=>l.evaluate(el=>{
        const map=pt=>{const s=new DOMPoint(pt.x,pt.y).matrixTransform(el.getScreenCTM());return [s.x,s.y];};
        return [map(el.points[0]),map(el.points[el.points.length-1])];
      });
      const preview=await ends(p.locator("[data-preview]"));
      for(let i=0;i<2;i++) for(let j=0;j<2;j++) near(preview[i][j],points[i][j],"pointer preview");
      await p.mouse.up();
      const line=p.locator('[data-ink-surface="canvas"] polyline');await line.waitFor({state:"attached"});
      const before=await ends(line);
      for(let i=0;i<2;i++) for(let j=0;j<2;j++) near(before[i][j],points[i][j],"kept under pointer");
      await p.keyboard.press("m");await zoom(p,points[0][0],points[0][1],-240);
      await eventually("frame at full size",async()=>Math.abs((await bounds(p,"[data-frame-id=phone] iframe")).width-390)<.5);
      const full=await bounds(p,"[data-frame-id=phone] iframe"), after=await ends(line);
      for(let i=0;i<2;i++){
        near(after[i][0]-full.x,2*(before[i][0]-f.x),"frame-relative x");
        near(after[i][1]-full.y,2*(before[i][1]-f.y),"frame-relative y");
      }
      const v=props(id)[keys(id)[0]];
      assert(v[0]===3 && v[4]===.5,"color and native width persisted");
    });
  });

  await test("two_readers_draw_concurrently_erase_whole_and_undo",async()=>{
    const id=make([cell()]);
    await visit(id,async p=>{
      // Independent browser processes give both readers a physical pointer
      // capture at once, including on Firefox where tabs share one mouse.
      const kind=ctx.browser.browserType();
      const second=await kind.launch({executablePath:process.env[kind.name()==="firefox"?"FFX":"CHROMIUM"]});
      const context=await second.newContext({viewport:{width:1440,height:960}});
      const other={page:await context.newPage()};
      try {
        await context.addCookies((await browserSession(server.origin,"canvas-reader")).cookies);
        await other.page.goto(server.origin+"/app/#/note/"+id);
        await other.page.locator('[data-ink-surface="canvas"]').waitFor({state:"attached"});
        const c=await bounds(p,viewport),x=c.x,y=c.y+100;
        await Promise.all([marker(p).click(),marker(other.page).click()]);
        const pairs=[[p,y],[other.page,y+75]];
        // Both pointers are down before either reader commits.
        await Promise.all(pairs.map(async([page,h])=>{await page.mouse.move(x-40,h);await page.mouse.down();await page.mouse.move(x+40,h);}));
        for(const [page] of pairs) assert(await page.locator("[data-preview]").count()===1,"each reader holds a live stroke");
        await Promise.all(pairs.map(([page])=>page.mouse.up()));
        await eventually("both strokes kept",()=>keys(id).length===2);
        for(const [page] of pairs) await eventually("both strokes, both surfaces on each reader",async()=>await page.locator("[data-ink]").count()===4);
        // After the concurrent pair, make a newer stroke on the other page.
        await draw(other.page,[[x-40,y+125],[x+40,y+125]]);
        await eventually("all three strokes echoed",async()=>await p.locator("[data-ink]").count()===6);
        await p.getByRole("button",{name:"Undo",exact:true}).click();
        await eventually("undo removed one complete stroke",async()=>await other.page.locator("[data-ink]").count()===4 && keys(id).length===2);
        const remaining=await other.page.locator('[data-ink-surface=note] polyline').evaluateAll(lines=>lines.map(l=>
          new DOMPoint(l.points[0].x,l.points[0].y).matrixTransform(l.getScreenCTM()).y).sort((a,b)=>a-b));
        near(remaining[0],y+75,"other reader's first stroke");near(remaining[1],y+125,"other reader's newest stroke");
        await p.getByRole("button",{name:"Erase",exact:true}).click();await p.mouse.click(x-20,y+75);
        await confirmContent(p);
        await eventually("erase took another reader's stroke",async()=>await other.page.locator("[data-ink]").count()===2);
        await other.page.getByRole("button",{name:"Undo",exact:true}).click();
        await eventually("all three gone",async()=>await p.locator("[data-ink]").count()===0 && keys(id).length===0);
      } finally {await second.close();}
    });
  });

  await test("full_note_refuses_new_ink_and_keeps_every_old_stroke",async()=>{
    const id=make([cell()]);
    await visit(id,async p=>{
      const c=await bounds(p,viewport),x=c.x,y=c.y+220;
      await marker(p).click();await draw(p,[[x-20,y],[x+20,y]]);
      await eventually("earlier stroke kept",()=>keys(id).length===1);
      const before=props(id);
      const pad=65536-Buffer.byteLength(JSON.stringify({...before,padding:""}))-8;
      patch(id,{padding:"x".repeat(pad)});
      await draw(p,[[x-22,y+50],[x+22,y+52]]);
      await p.getByRole("alert").filter({hasText:"drawings are full"}).waitFor();
      const after=props(id);
      delete after.padding;
      assert(JSON.stringify(before)===JSON.stringify(after),"all earlier props identical");
      assert(await p.locator("[data-ink]").count()===2 && !await p.locator("[data-preview]").count(),"refused stroke gone");
    });
  });

  await test("viewer_view_is_local_and_dirty_frames_wait_for_room",async()=>{
    const reader="live-pages-viewer";
    sy("members","grant","--principal",devPrincipal(reader),"--role","viewer","--scope","*");
    const fixtures=Array.from({length:7},(_,i)=>cell("#/queue",12+i*45,95+i*60,"v"+i));
    const id=make(fixtures);
    const {page:p,context}=await opened(id,reader);
    try {
      const before=props(id);
      const pages=p.locator("article iframe");
      await eventually("three loaded",async()=>await pages.count()===3);
      for(const f of ["v0","v1","v2"]) await frame(p,f).locator("[data-surface=queue-page]").waitFor();
      await p.locator('[data-frame-id=v3] [data-frame-waiting]').waitFor();
      const child=frame(p,"v0").locator("body");
      await child.evaluate(body=>{
        const input=body.ownerDocument.createElement("textarea"); body.prepend(input);input.value="draft";input.dispatchEvent(new Event("input",{bubbles:true}));
      });
      const held=await child.evaluate(el=>el.ownerDocument.defaultView.performance.timeOrigin);
      await p.locator('[data-frame-id=v2]').getByLabel("Unload page").evaluate(b=>b.click());
      await frame(p,"v3").locator("[data-surface=queue-page]").waitFor();
      await p.locator(viewport).evaluate(el=>el.dispatchEvent(new WheelEvent("wheel",{deltaY:275,cancelable:true})));
      await p.waitForTimeout(250);
      assert(await child.evaluate(el=>el.ownerDocument.defaultView.performance.timeOrigin)===held,"typed frame kept alive");
      await p.locator(viewport).evaluate(el=>el.dispatchEvent(new WheelEvent("wheel",{deltaX:1500,cancelable:true})));
      assert(await pages.count()===3,"pan past viewport alone unloads nothing");
      // A newly visible frame needs room. The two clean least-recent pages can give it up.
      patch(id,{"menger.canvas.frame.fresh":cell("#/board",1530,370,"fresh")});
      await frame(p,"fresh").locator("[data-board]").waitFor();
      assert(await pages.count()===3 && await child.evaluate(el=>el.querySelector("textarea").value)==="draft","no fourth frame, typed input survives eviction");
      const kept=props(id);delete kept["menger.canvas.frame.fresh"];
      assert(JSON.stringify(kept)===JSON.stringify(before),"viewer's pan never writes props");
      const transform=await p.locator("[data-canvas-world]").getAttribute("style");
      await p.reload();await p.locator(viewport).waitFor();
      assert(await p.locator("[data-canvas-world]").getAttribute("style")===transform,"view survives reload in this browser");
      await visit(id,async other=>{
        assert(await other.locator("[data-canvas-world]").getAttribute("style")!==transform,"second browser keeps its own view");
      });
    } finally {await context.close();}
  });
  await test("a_pan_cannot_overwrite_a_concurrent_frame_edit",async()=>{
    const id=make([cell()]);
    const first=await opened(id),other=await opened(id,"canvas-reader");
    try {
      const p=first.page,c=await bounds(p,viewport),x=c.x+12,y=c.y+c.height-30;
      await p.mouse.move(x,y);await p.mouse.down();await p.mouse.move(x+70,y);
      await other.page.locator("[data-frame-id=phone]").getByLabel("Frame size").selectOption("1");
      await eventually("new width seen during the pan",()=>p.locator("[data-frame-id=phone]").evaluate(e=>e.style.width==="768px"));
      await p.mouse.move(x+110,y);await p.mouse.up();
      assert(props(id)["menger.canvas.frame.phone"].w===768,"pan did not restore the old frame");
      const matrix=await other.page.locator("[data-canvas-world]").evaluate(e=>new DOMMatrix(getComputedStyle(e).transform).e);
      near(matrix,0,"other reader's view held still");
    } finally {await first.context.close();await other.context.close();}
  });
  await test("oldest_offscreen_page_makes_room_and_typing_warns",async()=>{
    const reader="limited-frame-reader";
    sy("members","grant","--principal",devPrincipal(reader),"--role","editor","--scope","*");
    const id=make([cell("#/queue",0,95,"old"),cell("#/queue",425,95,"next"),cell("#/queue",850,95,"keep"),cell("#/queue",1600,95,"new")]);
    const {page:p,context}=await opened(id,reader);
    try {
      const panBy=dx=>p.locator(viewport).evaluate((el,deltaX)=>el.dispatchEvent(new WheelEvent("wheel",{deltaX,cancelable:true})),dx);
      await frame(p,"old").locator("[data-surface=queue-page]").waitFor();
      await frame(p,"next").locator("[data-surface=queue-page]").waitFor();
      await panBy(430); await frame(p,"keep").locator("[data-surface=queue-page]").waitFor();
      assert(await p.locator("[data-frame-id=old] iframe").count()===1,"little out of view but no pressure");
      await panBy(850);await frame(p,"new").locator("[data-surface=queue-page]").waitFor();
      assert(!await p.locator("[data-frame-id=old] iframe").count() && await p.locator("[data-frame-id=next] iframe").count()===1,"oldest unseen evicted first");
      const field=frame(p,"new").locator("body");
      await field.evaluate(el=>{const t=el.ownerDocument.createElement("textarea");el.prepend(t);t.value="draft";t.dispatchEvent(new Event("input",{bubbles:true}));});

      await p.locator("[data-frame-id=new]").getByLabel("Unload page").evaluate(el=>el.click());
      await p.getByRole("alertdialog",{name:/typed/}).getByRole("button",{name:"Keep"}).click();
      assert( await field.evaluate(el=>el.querySelector("textarea").value)==="draft","cancel preserves the typed page");
    } finally {await context.close();}
  });

  await test("hostile_frame_records_are_bounded_and_independent_edits_merge",async()=>{
    const frames=[null,{},cell("https://example.invalid"),{...cell(),w:10,h:99999},cell("#/new",0,0,"phone"),
      ...Array.from({length:40},(_,i)=>cell("#/queue",4000+i*400,60,"far"+i))];
    const id=make(frames), original=props(id)["menger.canvas"].frames;
    await visit(id,async p=>{
      assert(await p.locator("article[data-frame-id]").count()===24,"only 24 unique valid frames");
      const f=p.locator("[data-frame-id=phone]");
      assert(await f.count()===1 && await f.locator("strong").innerText()==="#/queue","first valid id wins");
      const box=await f.locator(".glass").boundingBox();
      assert(box.width===240 && box.height===2560,"both size limits");
      const h=await f.locator("header").boundingBox();
      await p.mouse.move(h.x+12,h.y+10);await p.mouse.down();await p.mouse.move(h.x+42,h.y+30);
      patch(id,{"menger.canvas.frame.far0":cell("#/search",4900,99,"far0")});
      await p.mouse.up();
      await eventually("both frame patches kept",()=>{const v=props(id);return v["menger.canvas.frame.phone"]?.x===56 && v["menger.canvas.frame.far0"]?.x===4900;});
      assert(JSON.stringify(props(id)["menger.canvas"].frames)===JSON.stringify(original),"editing one frame never resends its siblings");
    });
  });
  await test("opaque_sandbox_cannot_embed_the_signed_in_app",async()=>{
    const {page,context}=await openPage("#/queue");
    try {
      await page.locator("[data-surface=queue-page]").waitFor();
      const refusals=[],responses=[],scripts=[];
      page.on("console",m=>{if(/frame-ancestors|x-frame-options/i.test(m.text()))refusals.push(m.text());});
      page.on("requestfailed",r=>{if(r.url().includes("/app/") && /csp|blocked.by.response|frame/i.test(r.failure()?.errorText))refusals.push(r.failure().errorText);});
      page.on("request",r=>{if(r.resourceType()==="script")scripts.push(r.url());});
      // Give the opaque document a real URL and no inherited frame-src.
      // Supply the fixture cookie on its child navigation so a third-party
      // cookie rule cannot substitute the login page for the signed-in app.
      await page.route("**/opaque-parent",route=>route.fulfill({contentType:"text/html",body:'<iframe src="/app/?opaque-child"></iframe>'}));
      const cookies=await context.cookies(server.origin);
      await page.route("**/app/?opaque-child",async route=>{
        const response=await route.fetch({headers:{...route.request().headers(),cookie:cookies.map(c=>c.name+"="+c.value).join("; ")}});
        responses.push([response.status(),response.headers()["content-security-policy"]]);
        await route.fulfill({response});
      });
      await page.evaluate(()=>{
        const opaque=document.createElement("iframe");opaque.sandbox="allow-scripts";opaque.src="/opaque-parent";document.body.append(opaque);
      });
      await eventually("opaque child got the app policy",()=>responses.some(([status,csp])=>status===200 && csp.includes("frame-ancestors 'self'")));
      await eventually("opaque parent refused",async()=>{
        for (const f of page.frames().filter(f=>f.parentFrame()?.url().endsWith("/opaque-parent"))) {
          const uri=await f.evaluate(()=>document.documentURI).catch(()=>"");
          if(/chrome-error:|about:(neterror|blankblocked)/.test(uri)) return true;
        }
        return refusals.length>0;
      });
      assert(!scripts.length,"the refused document never starts its runtime");
    } finally {await context.close();}
  });
  await test("ink_holds_300_ordinary_strokes_with_seven_live_pages",async()=>{
    const id=make(Array.from({length:7},(_,i)=>cell("#/queue",900+i*424,95,"f"+i)));
    await visit(id,async p=>{
      const c=await bounds(p,viewport), x=Math.round(c.x),y=c.y+185;
      await marker(p).click();
      const circle=Array.from({length:91},(_,i)=>[x+32*Math.cos(2*Math.PI*i/90),y+32*Math.sin(2*Math.PI*i/90)]);
      const arrow=[[x-32,y-8],[x+30,y+15],[x+22,y+1],[x+30,y+15],[x+13,y+17]];
      // A joined handwritten "low": a tall loop, a closed bowl and two downstrokes.
      const word=[[-43,8],[-35,1],[-28,-13],[-26,-20],[-30,-19],[-34,-10],[-36,3],[-33,9],[-27,10],
        [-19,4],[-15,-3],[-20,-4],[-24,0],[-24,7],[-20,10],[-15,8],[-12,1],[-15,-3],[-9,0],
        [-5,-4],[-6,5],[-4,10],[0,8],[5,-3],[4,6],[7,10],[11,8],[17,-4],[16,1],[21,1],[26,-2]].map(([a,b])=>[x+a,y+b]);
      for(const pts of [circle,arrow,word]) await draw(p,pts);
      await eventually("three ordinary strokes saved",()=>keys(id).length===3);
      const kept=props(id), strokes=keys(id).map(k=>kept[k]), patchData={};
      for(let i=3;i<300;i++) patchData["menger.ink."+i.toString(16).padStart(20,"0")]=strokes[i%3];
      patch(id,patchData);
      const all=props(id), bytes=Buffer.byteLength(JSON.stringify(all));
      assert(keys(id).length===300 && all["menger.canvas"].frames.length===7 && bytes<=65536,"server kept the seven frames and 300 captured-shape strokes");
      console.log("300 strokes and seven frames:",bytes,"bytes");
    });
  });

  await test("ink_follows_the_same_words_through_wrap_and_crdt_edits",async()=>{
    const id=make();
    const text="The survey identifies a particular paragraph where the reader can mark the word porcelain before the next firing.";
    sy("notes","save","--id",id,"--body",text);
    await visit(id,async p=>{
      const word=async page=>page.locator(col+" [data-block]").filter({hasText:"porcelain"}).first().evaluate(el=>{
        const walk=document.createTreeWalker(el,NodeFilter.SHOW_TEXT);
        for(let n=walk.nextNode();n;n=walk.nextNode()) {
          const at=n.data.indexOf("porcelain"); if(at<0) continue;
          const r=document.createRange();r.setStart(n,at+3);r.setEnd(n,at+4);
          const b=r.getBoundingClientRect();return [b.left+b.width/2,b.top+b.height/2];
        }
      });
      const offset=async page=>{
        const w=await word(page), pt=await page.locator('[data-ink-surface=note] polyline').evaluate(l=>{
          const a=new DOMPoint(l.points[0].x,l.points[0].y).matrixTransform(l.getScreenCTM());return [a.x,a.y];
        });
        return [pt[0]-w[0],pt[1]-w[1]];
      };
      await marker(p).click();
      const [x,y]=await word(p);await draw(p,[[x-9,y],[x+9,y]]);
      await eventually("anchored stroke kept",()=>keys(id).length===1 && !!props(id)[keys(id)[0]][1]);
      const start=await offset(p);
      const check=async page=>{
        const d=await offset(page);
        return Math.abs(d[0]-start[0])<=.5 && Math.abs(d[1]-start[1])<=.5;
      };
      await p.keyboard.press("m");
      const divider=p.getByRole("separator",{name:/the note and its slot/}),h=await divider.boundingBox();
      await drag(p,h.x+4,h.y+155,-133,0);await eventually("divider reflow follows the glyph",()=>check(p));
      await p.setViewportSize({width:1040,height:860});await eventually("window reflow follows the glyph",()=>check(p));
      const other=await opened(id,"canvas-reader");
      try {
        await eventually("second reader at original width sees same words",()=>check(other.page));
        const added="Material changes above.\n\n";
        const edit=async add=>other.page.locator(col+" .cm-editor").evaluate((el,{add,added})=>{
          const view=el.parentElement.editorView;view.dispatch({changes:add?{from:0,insert:added}:{from:0,to:added.length}});
        },{add,added});
        for(const add of [true,false]) {
          await edit(add);
          await eventually("remote CRDT edit arrived",()=>p.locator(col+" .cm-editor").evaluate((el,yes)=>el.parentElement.editorView.state.doc.toString().startsWith("Material changes")===yes,add));
          await eventually("same glyph after inserting or removing a paragraph",()=>check(p));
        }
      } finally {await other.context.close();}
    });
  });
  await test("note_popovers_and_drawer_take_the_pointer_above_ink",async()=>{
    const id=make();
    sy("notes","save","--id",id,"--body","The porcelain test needs another firing.");
    await visit(id,async p=>{
      const text=p.locator(col+" .cm-editor");
      await text.evaluate(el=>{const v=el.parentElement.editorView;v.focus();v.dispatch({selection:{anchor:4,head:13}});});
      await p.locator(col+" [data-action=ask-open]").click();
      await marker(p).click();
      const takesPointer=el=>{
        const r=el.getBoundingClientRect();
        return el.contains(document.elementFromPoint(r.left+r.width/2,r.top+r.height/2));
      };
      const ask=p.locator(col+" [data-ask] [data-field=instruction]");
      assert(await ask.evaluate(takesPointer),"ask form above ink");
      await ask.fill("Still porcelain?");await ask.press("Escape");
      await marker(p).click();
      await p.locator(col+" [data-action=share]").click();
      await marker(p).click();
      const card=p.getByRole("group",{name:"Who can read this"});
      assert(await card.evaluate(takesPointer),"share card above ink");
      await p.keyboard.press("/");
      // Wide enough for both, the open list is a column beside the note (2026-12-09), with no scrim: the list itself
      // takes the pointer; narrower, the drawer's scrim does, above the marker.
      const list=p.locator("[data-surface=editor-screen][data-drawer=open] [data-field=notes] [data-field=find]");
      await list.waitFor();
      const scrim=p.getByRole("button",{name:"close the notes"});
      const over=await scrim.isVisible() ? scrim : list;
      assert(await over.evaluate(takesPointer),"the open list (or its scrim) takes the pointer above the marker");
    });
  });
  await test("marker_gestures_and_ink_during_delayed_write",async()=>{
    const id=make([cell()]);
    await visit(id,async p=>{
      const c=await bounds(p,viewport), x=c.x,y=c.y+180;
      await marker(p).click();
      const toolbar=await marker(p).boundingBox(), note=await bounds(p,col);
      assert(toolbar.x>=note.x+note.width&&toolbar.x>=c.x,"the marker's tools are over the desk, off the text column");
      await p.evaluate(()=>{
        const hold=[],proto=WebSocket.prototype,old=proto.send;
        proto.send=function(data){if(typeof data==="string" && data.includes("notes.props"))hold.push([this,data]);else old.call(this,data);};
        window.releaseInk=()=>{proto.send=old;for(const [socket,data] of hold)old.call(socket,data);return hold.length;};
      });
      await draw(p,[[x-30,y],[x+30,y]]);
      assert(await p.locator("[data-ink]").count()===2 && !keys(id).length,"immediate ink before the write is sent");
      assert(await p.evaluate(()=>releaseInk())===1,"one held write");
      await eventually("kept ink replaces preview",()=>keys(id).length===1);
      await p.mouse.move(x-35,y+10);await p.mouse.wheel(0,90);
      await eventually("wheel scrolls the note while marking",()=>p.locator(col).evaluate(e=>e.scrollTop>=80));
      const world=p.locator("[data-canvas-world]");
      const matrix=()=>world.evaluate(e=>{const m=new DOMMatrix(getComputedStyle(e).transform);return [m.a,m.e,m.f];});
      const before=await matrix();
      await p.mouse.move(x+30,y);await p.mouse.wheel(50,30);
      await eventually("wheel pans live pages while marking",async()=>Math.abs((await matrix())[1]-before[1]+50)<.5);
      await zoom(p,x+40,y,240);await eventually("modified wheel zooms while marking",async()=>Math.abs((await matrix())[0]-.5)<.005);
      await p.locator(layer).evaluate((el,{x,y})=>{
        const send=(type,points)=>{const e=new Event(type,{cancelable:true,bubbles:true});Object.defineProperty(e,"touches",{value:points.map(([a,b])=>({clientX:a,clientY:b}))});el.dispatchEvent(e);};
        send("touchstart",[[x+40,y],[x+80,y]]);send("touchmove",[[x+20,y],[x+100,y]]);send("touchend",[]);
        send("touchstart",[[x-40,y],[x-80,y]]);send("touchmove",[[x-40,y-80],[x-80,y-80]]);send("touchend",[]);
      },{x,y});
      await eventually("two-touch pinch and note scroll",async()=>Math.abs((await matrix())[0]-1)<.005 && await p.locator(col).evaluate(el=>el.scrollTop>=160));
      assert(keys(id).length===1,"gestures never stored a second stroke");
    });
  });

  await test("pushing_the_interface_updates_each_open_page_frame",async()=>{
    const id=make([cell("#/board",15,95,"a"),cell("#/board",430,95,"b")],.66);
    const switchTo=async newer=>{
      if(ctx.load) return ctx.load(newer?(process.env.HOT_BUNDLE || "hot.tar"):(process.env.CANVAS_BUNDLE || "app122.tar"));
      const r=push(server,session,path.join(path.dirname(session),"signer.key"),newer?ctx.v2:ctx.v1);
      assert(r.type==="pushed","real interface push");
    };
    try {
      await switchTo(false);
      await visit(id,async p=>{
        const frames=["a","b"].map(i=>frame(p,i));
        for(const f of frames) {
          await f.locator("[data-board]").waitFor();
          assert(!await f.locator(".board-newer").count(),"original live board");
        }
        const documents=await Promise.all(frames.map(f=>f.locator("[data-board]").evaluate(el=>el.ownerDocument.defaultView.performance.timeOrigin)));
        await switchTo(true);
        for(const [i,f] of frames.entries()) {
          await f.locator(".board-newer").waitFor();
          assert(await f.locator("[data-board]").evaluate(el=>el.ownerDocument.defaultView.performance.timeOrigin)===documents[i],"open frame hot-swapped in place");
        }
      });
    } finally {if (!ctx.load) await switchTo(true);}
  });
}

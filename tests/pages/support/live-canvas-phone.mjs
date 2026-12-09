// APP-139. A real mobile Chromium context from the first navigation. CDP delivers
// physical contact IDs including both points of a pinch, through browser hit testing.
import { browserSession } from "../../../scripts/throwaway-login.mjs";

export async function phoneCanvas(ctx, {make, patch, props, cell, shot}) {
  const {test, assert, eventually, server, browser} = ctx;
  const view = "[data-canvas-view]", world = "[data-canvas-world]";
  const matrix = p => p.locator(world).evaluate(el=>{
    const {a,e,f}=new DOMMatrix(getComputedStyle(el).transform);
    return {z:a,x:e,y:f};
  });
  const near = (a,b,label,tol=1) => assert(Math.abs(a-b)<=tol, label+" ("+a+" vs "+b+")");
  const openDesk = p => p.getByRole("tab",{name:"Live pages"}).tap();
  async function visit(height, fn) {
    const frames=Array.from({length:7},(_,i)=>cell(["#/queue","#/board","#/search"][i%3],
      20+(i%3)*430,40+Math.floor(i/3)*920,"page"+i));
    const id=make(frames);
    patch(id,{"menger.comment.review":{x:600,y:540,frame:null,text:"Does the queue leave enough room for a thumb?",at:Date.now()-60000,by:"Reviewer"},
      "menger.reply.review.spacing":{text:"The last row clears the bottom menu. Try the shorter window with the keyboard open.",at:Date.now(),by:"Builder"}});
    const context=await browser.newContext({viewport:{width:390,height},hasTouch:true,isMobile:true});
    try {
      await context.addCookies((await browserSession(server.origin,"owner")).cookies);
      const p=await context.newPage(), cdp=await context.newCDPSession(p);
      const traffic={sockets:0,bytes:0};
      p.on("websocket",()=>traffic.sockets++);
      await cdp.send("Network.enable");
      cdp.on("Network.loadingFinished",e=>{traffic.bytes+=e.encodedDataLength;});
      await cdp.send("Performance.enable");
      const cost=async label=>{
        const metrics=Object.fromEntries((await cdp.send("Performance.getMetrics")).metrics.map(m=>[m.name,m.value]));
        console.log("phone cost",height,label,JSON.stringify({...traffic,
          frames:await p.locator("[data-frame-id] iframe").count(),documents:metrics.Documents,heapMiB:+(metrics.JSHeapUsedSize/1048576).toFixed(1)}));
      };
      const contacts=(type,...points)=>cdp.send("Input.dispatchTouchEvent",{type,touchPoints:points.map(([x,y],i)=>({x,y,id:i+1}))});
      await p.goto(server.origin+"/app/#/note/"+id);
      await p.getByRole("tab",{name:"Live pages"}).waitFor();
      await p.locator('[data-col=note] .cm-content').waitFor();
      await fn({p,id,contacts,cost,frames});
    } finally {await context.close();}
  }
  const surface=p=>p.locator(view).boundingBox();
  const deskState=p=>p.evaluate(()=>({scale:visualViewport.scale,x:scrollX,y:scrollY,
    text:getSelection().toString(),width:document.documentElement.scrollWidth}));
  async function gesture(send,from,to) {
    await send("touchStart",...from);
    for(let step=1;step<=5;step++) await send("touchMove",...from.map(([x,y],i)=>[x+(to[i][0]-x)*step/5,y+(to[i][1]-y)*step/5]));
    await send("touchEnd");
  }
  async function targets(p,selector,height) {
    const bar=await p.locator("[data-surface=app-top]").boundingBox();
    for(const el of await p.locator(selector).all()) {
      const r=await el.boundingBox(); if (!r) continue;
      assert(r.width>=43.99 && r.height>=43.99 && r.x>=0 && r.x+r.width<=390.1 && r.y>=0 && r.y+r.height<=Math.min(height,bar.y)+.1,
        (await el.getAttribute("aria-label") || await el.textContent())+" fits above the bar at 44px: "+JSON.stringify(r));
    }
  }
  for (const height of [844,508]) {
    await test("phone_canvas_opened_upright_"+height,()=>visit(height,async({p,cost,contacts})=>{
      assert(await p.locator("[data-frame-id] iframe").count()===0,"no frames while reading text");
      await cost("text");
      if(height===844) await shot(p,"phone-note");
      const start=Date.now();
      await openDesk(p);
      const pages=p.locator("[data-frame-id]");
      await eventually("seven page positions",async()=>await pages.count()===7);
      await eventually("three live overview pages",async()=>await pages.locator("iframe").count()===3);
      for(const iframe of await pages.locator("iframe").all()) await iframe.contentFrame().locator("app-frame .frame-page [data-slot=page] > *").waitFor({state:"attached"});
      console.log("phone overview ready",height,Date.now()-start,"ms");
      await cost("overview");
      const xs=await pages.evaluateAll(els=>els.map(e=>{const r=e.getBoundingClientRect();return [r.left,r.right]}));
      assert(xs.every(([l,r])=>l>=0 && r<=390.1),"all three columns fit across the phone: "+JSON.stringify(xs));
      assert(await p.locator("[data-frame-waiting]").count()===4,"four page placeholders");
      await p.locator('[data-comment=review]').waitFor();
      await targets(p,'[role=tab], [data-canvas-view] form button, [data-marker-tools] button',height);
      if(height===844) await shot(p,"phone-desk");
      const page=p.locator('[data-frame-id=page0]');
      await page.locator("[data-frame-cover]").tap({position:{x:12,y:60}});
      await p.locator("[data-frame-id=page0][data-active]").waitFor();
      assert(await page.locator("[data-frame-cover]").count()===0,"a tap hands input to the page");
      if(height===844) await shot(p,"phone-page");
      const tools=p.getByRole("button",{name:"Page tools"});
      await tools.tap();
      await targets(p,"[data-page-controls] :is(button,select,a)",height);
      await tools.tap();
      // The first tap selected the frame. A second, on its real queue, reaches the child.
      const child=page.locator("iframe").contentFrame();
      const topAction=child.locator('[data-surface=queue-page] button:visible').first();
      await topAction.waitFor();
      const inside=await topAction.boundingBox();
      let clicked=false;
      await p.exposeFunction("phonePageClick",()=>{clicked=true});
      await topAction.evaluate(el=>el.addEventListener("click",()=>el.ownerDocument.defaultView.parent.phonePageClick(),{once:true}));
      await p.touchscreen.tap(inside.x+inside.width/2,inside.y+inside.height/2);
      await eventually("the activated page receives its next tap",()=>clicked);
      const activeBefore=await matrix(p), r=await surface(p);
      const y=r.y+205;
      await gesture(contacts,[[105,y],[165,y]],[[85,y],[185,y]]);
      const activeAfter=await matrix(p);
      near(activeAfter.z/activeBefore.z,100/60,"pinch inside the active frame",.025);
      near((await deskState(p)).scale,1,"browser scale inside active frame",.001);
      await p.getByRole("button",{name:"Back to desk"}).tap();
      // The native picker also reaches pages too small or too far away to tap.
      await p.getByRole("combobox",{name:"Go to page"}).selectOption("page6");
      const last=p.locator("[data-frame-id=page6][data-active]");
      await last.locator("iframe").contentFrame().locator("[data-surface=queue-page]").waitFor();
      assert(await p.locator("[data-frame-id] iframe").count()===3,"the seventh page took a seat");
      await cost("page7");
      await p.getByRole("button",{name:"Back to desk"}).tap();
      await p.getByRole("tab",{name:"note",exact:true}).tap();
      await p.locator('[data-col=note] .cm-content').waitFor();
    }));
    await test("phone_canvas_pan_and_pinch_"+height,()=>visit(height,async({p,contacts,id})=>{
      await openDesk(p);
      const r=await surface(p), y=r.y+Math.min(148,r.height/2);
      const a=await matrix(p);
      await gesture(contacts,[[50,y]],[[82,y+32]]);
      const b=await matrix(p);near(b.x-a.x,32,"pan x"); near(b.y-a.y,32,"pan y");
      await gesture(contacts,[[62,y],[142,y]],[[42,y+18],[202,y+18]]);
      const c=await matrix(p); near(c.z/b.z,2,"span doubles zoom",.015);
      near(c.x,122-(102-b.x)*2,"moving midpoint x");near(c.y,y+18-r.y-(y-r.y-b.y)*2,"moving midpoint y");
      const state=await deskState(p);
      assert(state.scale===1 && !state.x && !state.y && !state.text && state.width===390,"browser stays put: "+JSON.stringify(state));
      assert(await p.locator("[data-frame-id][data-active]").count()===0,"a drag or pinch never enters a page");
      await p.reload(); await openDesk(p); const restored=await matrix(p);
      for(const k of ["x","y","z"]) near(restored[k],c[k],"restore "+id+" "+k,.01);
    }));
    await test("phone_canvas_pin_and_chat_"+height,()=>visit(height,async({p,id,contacts})=>{
      await openDesk(p);
      const pin=p.locator("[data-comment=review]"); await pin.waitFor();
      const first=await pin.boundingBox(), before=await matrix(p), original=props(id)["menger.comment.review"];
      await gesture(contacts,[[first.x+20,first.y+20]],[[first.x+42,first.y+32]]);
      assert(await p.locator("[data-comment-chat]").count()===0,"dragging from a pin never opens its chat");
      await eventually("the touch drag saves the existing pin",async()=>{const saved=props(id)["menger.comment.review"];return saved.x!==original.x || saved.y!==original.y || saved.frame!==original.frame;});
      assert(JSON.stringify(before)===JSON.stringify(await matrix(p)),"dragging the pin preserves the canvas view");
      await p.reload();await openDesk(p);await pin.waitFor();
      const hit=await pin.boundingBox();assert(hit.width>=44 && hit.height>=43.99,"pin target "+JSON.stringify(hit));
      await pin.tap();
      const chat=p.getByRole("dialog",{name:"Comment 1"});await chat.waitFor();
      await chat.evaluate(el=>Promise.all(el.getAnimations().map(a=>a.finished)));
      const r=await chat.boundingBox();
      for(const [k,n] of Object.entries({x:0,y:0,width:390,height})) near(r[k],n,k);
      for(const words of ["Does the queue leave enough room for a thumb?","The last row clears the bottom menu."]) {
        await chat.locator("[data-surface=ticket-view]").filter({hasText:words}).waitFor();
      }
      // The owner, 2026-12-08, from a phone (canvas chat ff5b9bdb on note 540tjd3a): "this comment box doesn't work
      // on mobile, and it doesn't use the new component. it should". The field is comment-composer's pill; a
      // finger's tap puts the caret in it, the words typed are kept by the Send a finger taps, and the field is
      // inside the window, above its foot.
      {
        assert(await chat.locator("[data-comment-composer]").count()===1 && await chat.locator("textarea").count()===1,"the chat's field is comment-composer");
        const field=chat.getByRole("textbox",{name:"Respond"}), box=await field.boundingBox();
        assert(box.x>=0 && box.x+box.width<=390 && box.y+box.height<=height,"the field is in the window: "+JSON.stringify(box));
        await p.touchscreen.tap(box.x+box.width/2,box.y+box.height/2);
        await eventually("a tap puts the caret in the field",()=>field.evaluate(el=>document.activeElement===el));
        await p.keyboard.type("Answered by touch "+height);
        await chat.getByRole("button",{name:"Send response"}).tap();
        await eventually("the tapped Send keeps the response",()=>Object.entries(props(id)).some(([k,v])=>k.startsWith("menger.reply.review.") && v?.text==="Answered by touch "+height));
        await eventually("and empties the field",async()=>await field.inputValue()==="");
        // The steps below move and close the chat with the keyboard down, as they were written.
        await field.evaluate(el=>el.blur());
      }
      if(height===844 && process.env.CANVAS_SHOTS) {
        // Chromium's native tap highlight fades after pointerup, outside the
        // document animation timeline. Photograph the conversation at rest.
        await p.waitForTimeout(500);
        await shot(p,"phone-chat");
      }
      const head=await chat.locator("[data-chat-head]").boundingBox();
      await gesture(contacts,[[head.x+24,head.y+18]],[[head.x+68,head.y+66]]);
      const floating=await chat.boundingBox();
      assert(floating.x>0 && floating.y>0 && floating.width<390 && floating.height<height &&
        floating.x+floating.width<=390 && floating.y+floating.height<=height,"touching and dragging the header detaches a viewport-fitting panel");
      const saved=props(id)["menger.comment.review"];
      assert(JSON.stringify(await matrix(p))===JSON.stringify(before),"moving the panel preserves the canvas view");
      await chat.getByRole("button",{name:"Close comment"}).tap();
      await chat.waitFor({state:"detached"});
      assert(JSON.stringify(saved)===JSON.stringify(props(id)["menger.comment.review"]),"moving the panel preserves its saved pin");
      await pin.tap();await chat.waitFor();await chat.evaluate(el=>Promise.all(el.getAnimations().map(a=>a.finished)));
      near((await chat.boundingBox()).width,390,"reopening restores the full phone width");
      assert(JSON.stringify(before)===JSON.stringify(await matrix(p)),"closing returns to the same view");
    }));
    await test("phone_canvas_comment_and_marker_"+height,()=>visit(height,async({p,id,contacts})=>{
      await openDesk(p);
      const r=await surface(p), y=r.y+Math.min(175,r.height*.48);
      const before=await matrix(p);
      await p.getByRole("button",{name:/^Comment/}).tap();
      await gesture(contacts,[[80,y]],[[130,y+14]]);
      assert(await p.locator("[data-comment-draft]").count()===0,"a drag in Comment never pins");
      await p.touchscreen.tap(86,y);
      const field=p.getByRole("textbox",{name:"Comment"}); await field.fill("Keep this alignment");
      await p.getByRole("button",{name:"Post comment",exact:true}).tap();
      await eventually("pin at the touched place",async()=>{
        const pin=p.getByRole("button",{name:/Pinned comment.*Keep this alignment/});
        const box=await pin.boundingBox();return box && Math.abs(box.x-86)<2 && Math.abs(box.y-y)<2;
      });
      await p.getByRole("button",{name:/^Marker/}).tap();
      await targets(p,"[data-marker-tools] :is(button,select)",height);
      await gesture(contacts,[[108,y+15]],[[180,y+27]]);
      const ink=()=>Object.keys(props(id)).filter(k=>k.startsWith("menger.ink."));
      await eventually("the finger left a saved stroke",()=>ink().length===1);
      const poly=p.locator('[data-ink-surface=canvas] [data-ink]').first();
      const ends=await poly.evaluate(el=>[0,el.points.length-1].map(i=>el.points.getItem(i).matrixTransform(el.getScreenCTM())).map(({x,y})=>[x,y]));
      near(ends[0][0],108,"stroke starts at finger"); near(ends[0][1],y+15,"first y");
      near(ends[1][0],180,"stroke follows finger"); near(ends[1][1],y+27,"last y");
      assert(JSON.stringify(before)===JSON.stringify(await matrix(p)),"neither drawing nor commenting pans");
      if(height===844) await shot(p,"phone-marker");
      await p.getByRole("button",{name:"Erase",exact:true}).tap(); await p.touchscreen.tap(146,y+21);
      await p.getByRole("button",{name:"Confirm",exact:true}).tap();
      await eventually("erase removed stroke",()=>!ink().length);
      await p.getByRole("button",{name:"Undo",exact:true}).tap();
      await eventually("Undo restored stroke",()=>ink().length===1);
      await p.getByRole("button",{name:"Erase",exact:true}).tap();
      await gesture(contacts,[[90,y],[150,y]],[[60,y],[180,y]]);
      near((await matrix(p)).z/before.z,2,"two contacts navigate with Marker selected",.02);
      assert(ink().length===1,"the pinch discarded its stroke preview");
    }));
  }
}

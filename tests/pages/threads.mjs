// The directory reads the same thread opened on its source page.
import { makeKey, writeSession } from "../../scripts/throwaway-login.mjs";
import { synapse } from "../../scripts/ui-throwaway.mjs";
import { slide, cameFromTheRight, leftToTheRight, sideways } from "./support/drawer-slide.mjs";

export default async ({ test, assert, eventually, sy, openPage, server, path, fs }) => {
  const make = (text) => sy("threads","create","--anchor.route","#/board?directory=check","--anchor.path","body",
    "--anchor.fx","0.2","--anchor.fy","0.2","--text",text).find(e=>e.thread).thread;
  await test("page_pin_moves_independently_and_opens_in_place",async()=>{
    const thread=make("Move this comment pin");
    const {context,page}=await openPage(thread.anchor.route,{signedIn:true});
    try {
      const pin=page.locator('[data-mark-id="'+thread.id+'"]'), dialog=page.locator("[data-page-thread]");
      const box=()=>pin.boundingBox(), center=r=>({x:r.x+r.width/2,y:r.y+r.height/2});
      await pin.waitFor();
      const first=center(await box()), route=page.url();
      await page.evaluate(()=>{window.originalBoard=document.querySelector(".board-head");window.pinScroll=[scrollX,scrollY];});
      await pin.hover();
      await eventually("hover enlarges only the icon",async()=>pin.evaluate(el=>new DOMMatrix(getComputedStyle(el,"::after").transform).a>1.1));
      assert(Math.abs(center(await box()).x-first.x)<1,"hover preserves the anchor");
      await page.mouse.move(first.x,first.y);await page.mouse.down();
      await page.mouse.move(first.x+76,first.y+32,{steps:6});await page.mouse.up();
      const moved=()=>sy("threads","get","--id",thread.id).find(r=>r.thread).thread.anchor;
      await eventually("the new page anchor was saved",async()=>JSON.stringify(moved())!==JSON.stringify(thread.anchor));
      assert(await dialog.count()===0,"releasing a moved pin leaves the thread closed");
      await eventually("the pin follows the new anchor",async()=>Math.abs(center(await box()).x-first.x-76)<2);
      const saved=center(await box());
      await pin.click();await dialog.getByText(thread.text,{exact:true}).waitFor();
      const same=await page.evaluate(()=>window.originalBoard===document.querySelector(".board-head") && scrollX===window.pinScroll[0] && scrollY===window.pinScroll[1]);
      assert(same && page.url()===route,"opening preserves the route, board instance and scroll");
      await eventually("opening settles",async()=>dialog.evaluate(el=>!el.getAnimations().length));
      const head=await dialog.locator("header").boundingBox(), before=await dialog.boundingBox();
      await page.mouse.move(head.x+20,head.y+8);await page.mouse.down();
      await page.mouse.move(head.x+90,head.y+40,{steps:5});await page.mouse.up();
      assert((await dialog.boundingBox()).x>before.x+40,"the discussion moves by its header");
      assert(Math.abs(center(await box()).x-saved.x)<1,"moving the discussion leaves its icon in place");
      await dialog.getByRole("button",{name:"Close thread"}).click();await dialog.waitFor({state:"detached"});
      await page.reload();await pin.waitFor();
      assert(Math.abs(center(await box()).x-saved.x)<2,"the saved anchor survives reload");
      await pin.focus();await page.keyboard.press("Enter");await dialog.getByText(thread.text,{exact:true}).waitFor();
      // The owner, 2026-12-09: "the comment thread right click should allow me to copy the thread link".
      await context.grantPermissions(["clipboard-read","clipboard-write"]).catch(()=>{});
      await dialog.locator("header strong").click({button:"right"});
      await page.locator('[data-menu-item="copy-thread-link"]').click();
      const copied=await page.evaluate(()=>navigator.clipboard.readText()).catch(()=>null);
      assert(copied===null || copied===new URL("#/threads?"+new URLSearchParams({thread:thread.id}),page.url()).href,"the menu copies the thread's link: "+copied);
      await dialog.getByRole("link",{name:"Open in Threads"}).click();
      await page.locator("[data-thread-conversation] article").getByText(thread.text,{exact:true}).waitFor();
      assert(new URLSearchParams(new URL(page.url()).hash.split("?")[1]).get("thread")===thread.id,"the comment opens its own thread");
    } finally {sy("threads","resolve","--id",thread.id);await context.close();}
  });
  await test("page_discussion_detaches_from_its_pin_with_a_touch_drag",async()=>{
    const thread=make("Move only this phone discussion");
    const {page,context}=await openPage(thread.anchor.route,{signedIn:true});
    try{
      await page.setViewportSize({width:390,height:844});
      const cdp=await context.newCDPSession(page);
      await cdp.send("Emulation.setTouchEmulationEnabled",{enabled:true,maxTouchPoints:1});
      const touch=(type,x,y)=>cdp.send("Input.dispatchTouchEvent",{type,touchPoints:type==="touchEnd" ? [] : [{x,y,id:1}]});
      const pin=page.locator('[data-mark-id="'+thread.id+'"]'), dialog=page.locator("[data-comment-chat]"); // on a phone the thread is comment-thread, the canvas chat's window (owner, 2026-12-09)
      await pin.waitFor();const anchor=await pin.boundingBox(), route=page.url();
      const tap=async()=>{await touch("touchStart",anchor.x+anchor.width/2,anchor.y+anchor.height/2);await touch("touchEnd");};
      await tap();await dialog.getByText(thread.text,{exact:true}).waitFor();
      await dialog.evaluate(el=>Promise.all(el.getAnimations().map(a=>a.finished)));
      assert((await dialog.boundingBox()).width===390,"opens full screen on the phone");
      const header=await dialog.locator("header").boundingBox();
      await touch("touchStart",header.x+32,header.y+9);
      for(let i=1;i<=5;i++)await touch("touchMove",header.x+32+10*i,header.y+9+12*i);
      await touch("touchEnd");
      const frame=await dialog.boundingBox();
      assert(frame.x>0 && frame.y>0 && frame.width<390 && frame.height<844 && frame.x+frame.width<=390 && frame.y+frame.height<=844,"dragged frame fits");
      assert(page.url()===route && (await pin.boundingBox()).x===anchor.x,"dragging the discussion keeps its page and mark");
      await dialog.getByRole("button",{name:"Close comment"}).click();await dialog.waitFor({state:"detached"});
      await tap();await dialog.waitFor();await dialog.evaluate(el=>Promise.all(el.getAnimations().map(a=>a.finished)));
      assert((await dialog.boundingBox()).width===390,"the next tap reopens the same conversation full screen");
    }finally{sy("threads","resolve","--id",thread.id);await context.close();}
  });
  await test("threads_directory_updates_and_opens_the_source", async()=>{
    const first=make("Threads directory browser fixture");
    const {context,page}=await openPage("#/threads",{signedIn:true});
    let second;
    try {
      const directory=page.locator("[data-surface=threads-page]");
      const row=id=>directory.locator(`[data-thread-id="${id}"]`);
      await row(first.id).waitFor();
      await page.setViewportSize({width:390,height:844});
      assert(await directory.evaluate(e=>e.scrollWidth<=e.clientWidth),"mobile directory fits its viewport");
      second=make("Another live conversation");
      await row(second.id).waitFor();
      await directory.getByRole("searchbox").fill("browser fixture");
      await row(second.id).waitFor({state:"detached"});
      await directory.getByRole("searchbox").fill("");
      await row(second.id).waitFor();
      sy("threads","resolve","--id",second.id);
      await row(second.id).waitFor({state:"detached"});
      await directory.getByRole("searchbox").fill("browser fixture");
      await row(first.id).locator("a").click();
      const conversation=page.locator("[data-thread-conversation]");
      await conversation.getByText(first.text,{exact:true}).last().waitFor();
      assert(page.url().includes("#/threads?thread="+first.id),"opens within Threads");
      for (const width of [1440,390]) {
        await page.setViewportSize({width,height:844});
        if(process.env.SHOTS_DIR){await page.waitForTimeout(1200);await page.screenshot({path:process.env.SHOTS_DIR+"/threads-page-"+width+".png"});}
        const dock=await conversation.evaluate(async el=>{
          const form=el.querySelector("form"), pane=el.querySelector(".scroll");
          const gap=()=>el.closest(".threads-page").getBoundingClientRect().bottom-form.getBoundingClientRect().bottom;
          const before=gap(), filler=document.createElement("div");
          filler.style.minHeight="3000px";pane.querySelector(".transcript").append(filler);
          pane.scrollTop=700;
          await new Promise(requestAnimationFrame);
          const after=gap(), scrolled=pane.scrollTop;filler.remove();
          return {before,after,scrolled};
        });
        assert(dock.before>=0 && dock.before<=16 && Math.abs(dock.after-dock.before)<=1 && dock.scrolled>=699,
          `composer stays docked for short and scrolling conversations at ${width}px: ${JSON.stringify(dock)}`);
      }
      const more=page.locator("[data-action='pages.open']");
      const bar=page.locator("[data-surface=app-top]");
      const bounds=await directory.boundingBox(), nav=await bar.boundingBox();
      assert(Math.abs(bounds.width-390)<2 && bounds.y+bounds.height<=nav.y+1,"phone conversation fits above Menger navigation");
      assert((await conversation.getByRole("button",{name:"Send reply"}).boundingBox()).y<nav.y,"composer sits inside the frame");
      await more.click();
      await page.getByRole("listbox").waitFor();
      await page.keyboard.press("Escape");
      await page.getByRole("listbox").waitFor({state:"hidden"});
      // The field's two shapes (the owner's reference, thread bdk5yypv): a row while its words fit one line,
      // and past that the words across the top with the + and the send under them.
      const field=conversation.getByRole("textbox",{name:"Reply"}), entry=conversation.locator("[data-composer-shape]");
      const plus=conversation.locator("[data-chat-file]").locator(".."), post=conversation.getByRole("button",{name:"Send reply"});
      await field.fill("short");
      assert(await entry.getAttribute("data-composer-shape")==="row","one line is a row");
      
      await field.fill("a field that is asked to hold more words than one line of a phone can show ".repeat(2));
      await eventually("the field goes tall past one line",async()=>await entry.getAttribute("data-composer-shape")==="tall");
      const f=await field.boundingBox(), pl=await plus.boundingBox(), po=await post.boundingBox(), en=await entry.boundingBox();
      assert(pl.y>=f.y+f.height-1 && po.y>=f.y+f.height-1,"the + and the send sit under the words");
      assert(f.width>en.width-40 && pl.x<en.x+20 && po.x+po.width>en.x+en.width-20,"the words take the width, the buttons the two ends");
      
      await field.fill("");
      await eventually("emptied, it is a row again",async()=>await entry.getAttribute("data-composer-shape")==="row");
      await field.fill("Reply from the workspace");
      await conversation.getByRole("button",{name:"Send reply"}).click();
      await conversation.locator("article").getByText("Reply from the workspace").waitFor();
      await page.reload();
      await conversation.locator("article").getByText("Reply from the workspace").waitFor();
      await conversation.getByRole("button",{name:"Conversation details"}).click();
      const source=conversation.getByRole("link",{name:"Open original location"});
      assert(await source.getAttribute("href")==="#/board?directory=check&discussion="+first.id,"preserves the source anchor");
      // There is no list to go back to (owner, 2026-12-09): on a phone the panel is one press away, over the thread.
      assert(await directory.getAttribute("data-panel")==="closed","on a phone a chosen thread has the room");
      await conversation.getByRole("button",{name:"Show conversations"}).click();
      await row(first.id).waitFor();
      assert(await conversation.getByRole("textbox",{name:"Reply"}).isVisible(),"the thread stays under the panel");
      sy("threads","resolve","--id",first.id);
      await row(first.id).waitFor({state:"detached"});
    } finally {
      sy("threads","resolve","--id",first.id);
      if(second)sy("threads","resolve","--id",second.id);
      await context.close();
    }
  });
  await test("threads_directory_opens_and_resolves_canvas_discussions", async()=>{
    const note=sy("notes","create","--title","Threads canvas fixture","--body","A note with a canvas and an anchored question.").find(e=>e.note).note.id;
    const patch=(value)=>sy("threads","canvas","--id",note,"--patch",JSON.stringify(value));
    const pin="directory-check", key="menger.comment."+pin;
    sy("notes","props","--id",note,"--patch",JSON.stringify({"menger.canvas":{frames:[]}}));
    const native=sy("notes","ask","--id",note,"--from","0","--to","6","--text","Native margin thread?").find(e=>e.thread).thread.thread;
    const {context,page}=await openPage("#/threads",{signedIn:true});
    try {
      const directory=page.locator("[data-surface=threads-page]");
      const nativeRow=directory.getByRole("link",{name:/Native margin thread/});
      await nativeRow.waitFor();
      await nativeRow.click();
      const conversation=page.locator("[data-thread-conversation]");
      await conversation.locator("article").getByText("Native margin thread?",{exact:true}).waitFor();
      await page.setViewportSize({width:1440,height:900});
      const icon=page.getByRole("navigation",{name:"Main",exact:true}).getByRole("link",{name:"Threads",exact:true});
      const search=directory.getByRole("searchbox"), draft=conversation.getByRole("textbox",{name:"Reply"});
      const route=page.url();
      // The panel is open beside the thread on a desktop (owner, 2026-12-09: "the side panel open"), and the
      // sidebar's Threads closes and opens it.
      await eventually("desktop thread panel starts open",async()=>await icon.getAttribute("aria-expanded")==="true" && await search.isVisible());
      await draft.fill("Passage reply");
      await icon.click();
      await search.waitFor({state:"hidden"});
      await icon.press("Enter");
      await search.waitFor();
      assert(page.url()===route && await draft.inputValue()==="Passage reply","panel toggle preserves the open conversation and draft");
      // As the reader left it: closed, it stays closed through a reload of the thread's link.
      await icon.click();
      await search.waitFor({state:"hidden"});
      await page.reload();
      await conversation.locator("article").getByText("Native margin thread?",{exact:true}).waitFor();
      assert(!await search.isVisible() && await icon.getAttribute("aria-expanded")==="false","the closed panel is kept");
      await conversation.getByRole("button",{name:"Show conversations"}).click();
      await search.waitFor();
      await draft.fill("Passage reply");
      await conversation.getByRole("button",{name:"Send reply"}).click();
      await conversation.locator("article").getByText("Passage reply").waitFor();
      await nativeRow.waitFor();
      patch({[key]:{x:50,y:90,text:"Canvas thread directory fixture",by:"builder",at:Date.now()}});
      const row=directory.getByRole("link",{name:/Canvas thread directory fixture/});
      await row.waitFor();
      const href="#/note/"+note+"?comment="+pin;

      await directory.getByRole("searchbox").fill("Threads canvas fixture");
      await row.waitFor();
      await row.click();
      await conversation.locator("article").getByText("Canvas thread directory fixture",{exact:true}).waitFor();
      await conversation.getByRole("textbox",{name:"Reply"}).fill("Canvas reply");
      await conversation.getByRole("button",{name:"Send reply"}).click();
      await conversation.locator("article").getByText("Canvas reply").waitFor();
      await conversation.getByRole("button",{name:"Conversation details"}).click();
      assert(await conversation.getByRole("link",{name:"Open original location"}).getAttribute("href")===href,"same canvas pin");
      await row.waitFor();
      patch({["menger.resolved."+pin]:{at:Date.now(),by:"builder"}});
      await row.waitFor({state:"detached"});
    } finally {
      sy("notes","delete","--id",note);
      await context.close();
    }
  });
  // The owner, on page discussion qbd4fcw9 and bqpvd312 (2026-12-07): Enter sends and a modifier with Enter
  // makes a new line, text wraps and never overflows, ticket names are links, and the panel keeps its head
  // and its field in view while the source of the comment draws.
  for (const width of [1280,390]) await test("page_discussion_sends_on_enter_wraps_and_links_tickets_"+width,async()=>{
    const target=sy("tickets","create","--epic",width===390 ? "PILLPHONE" : "PILLDESK","--kind","scope","--title","A ticket a thread names")[0].ticket;
    const long="x".repeat(240);
    const thread=sy("threads","create","--anchor.route","#/board?discussion-check="+width,"--anchor.path",".board-head",
      "--anchor.fx","0.5","--anchor.fy","0.5","--text","See "+target.id+" first. "+long).find(e=>e.thread).thread;
    const {context,page}=await openPage(thread.anchor.route,{signedIn:true});
    try {
      await page.setViewportSize({width,height:844});
      // On a phone the thread is comment-thread, the canvas chat's window (owner, 2026-12-09: "even that one should
      // be the actual mobile thread ui too"): its marks, its field "Respond".
      const S=width===390 ? {dialog:"[data-comment-chat]",talk:"[data-chat-talk]",words:"[data-chat-words],[data-reply-text]",reply:"[data-reply-text]",field:"Respond"}
        : {dialog:"[data-page-thread]",talk:"[data-thread-talk]",words:"[data-comment-words]",reply:"article",field:"Reply"};
      const pin=page.locator('[data-mark-id="'+thread.id+'"]'), dialog=page.locator(S.dialog);
      await pin.waitFor();await pin.click();
      await dialog.locator(S.words).first().waitFor();
      await dialog.evaluate(el=>Promise.all(el.getAnimations().map(a=>a.finished)));
      const pill=dialog.locator('a.tpill[data-pill="'+target.id+'"]');
      await eventually("the ticket named in the thread is a link to it",async()=>await pill.count()===1);
      assert((await pill.getAttribute("href")).includes(target.id),"the pill links to the ticket");
      const talk=dialog.locator(S.talk), field=dialog.getByRole("textbox",{name:S.field});
      // The source preview draws in a frame of the page; it must not scroll the panel that holds it.
      await eventually("the source drew",async()=>dialog.locator("[data-comment-source=element] iframe").evaluate(f=>!!f.contentDocument?.querySelector(".board-head")).catch(()=>false),15_000);
      await page.waitForTimeout(400);
      const fit=await dialog.evaluate((el,S)=>{
        const box=el.getBoundingClientRect(), head=el.querySelector("header").getBoundingClientRect(), talk=el.querySelector(S.talk);
        const foot=el.querySelector("footer").getBoundingClientRect();
        return {head:head.top>=box.top-1 && head.bottom<=box.bottom, foot:foot.bottom<=box.bottom+1 && foot.top>=box.top,
          panelScroll:el.scrollLeft+el.scrollTop, talkX:talk.scrollLeft, wide:talk.scrollWidth-talk.clientWidth,
          words:[...el.querySelectorAll(S.words)].every(w=>w.scrollWidth<=w.clientWidth+1)};
      },S);
      if(process.env.SHOTS_DIR)await page.screenshot({path:process.env.SHOTS_DIR+"/discussion-"+width+".png"});
      assert(fit.head && fit.foot && fit.panelScroll===0 && fit.talkX===0,"the head and the field stay in the panel, nothing scrolled it: "+JSON.stringify(fit));
      assert(fit.wide<=1 && fit.words,"a long word wraps; nothing overflows the conversation: "+JSON.stringify(fit));
      await field.click();
      await field.pressSequentially("First line");
      await field.press("Shift+Enter");
      await field.pressSequentially("second");
      await field.press("Control+Enter");
      await field.pressSequentially("third");
      assert(await field.inputValue()==="First line\nsecond\nthird","Shift+Enter and Ctrl+Enter make new lines");
      assert(sy("threads","get","--id",thread.id).filter(e=>e.type==="message").length===0,"nothing is sent yet");
      await field.press("Enter");
      await eventually("Enter sends the reply",()=>sy("threads","get","--id",thread.id).some(e=>e.type==="message" && e.message.text==="First line\nsecond\nthird"));
      await eventually("the field is cleared and the reply drawn",async()=>await field.inputValue()==="" && await dialog.locator(width===390 ? S.words : "article").count()===2);
      assert(await (width===390 ? dialog.locator(S.reply).last() : dialog.locator("article").last().locator("[data-comment-words]")).evaluate(el=>el.getClientRects()[0] && el.offsetHeight>2.5*parseFloat(getComputedStyle(el).lineHeight)),"the reply keeps its three lines");
      const fieldBox=await field.boundingBox(), box=await dialog.boundingBox();
      assert(fieldBox.y+fieldBox.height<=box.y+box.height,"the field is inside the panel after sending");
      if(process.env.SHOTS_DIR)await page.screenshot({path:process.env.SHOTS_DIR+"/discussion-sent-"+width+".png"});
    } finally {sy("threads","resolve","--id",thread.id);await context.close();}
  });
  // The owner, 2026-12-09, typing in a comment with four pictures attached: "I believe is vertial! what the heck and
  // the height is increaseing whith each leatter". With two or more attachments the field split its draft unevenly,
  // so each letter typed came back with a line break before it.
  await test("typing_after_two_attachments_stays_on_one_line",async()=>{
    const thread=sy("threads","create","--anchor.route","#/board?attach-check=1","--anchor.path",".board-head",
      "--anchor.fx","0.5","--anchor.fy","0.5","--text","A thread to attach to").find(e=>e.thread).thread;
    const {context,page}=await openPage(thread.anchor.route,{signedIn:true});
    try {
      await page.setViewportSize({width:1280,height:844});
      const pin=page.locator('[data-mark-id="'+thread.id+'"]'), dialog=page.locator("[data-page-thread]");
      await pin.waitFor();await pin.click();
      const field=dialog.getByRole("textbox",{name:"Reply"});
      await field.waitFor();
      const png=Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==","base64");
      const picker=dialog.locator("input[type=file]");
      for(let i=1;i<=3;i++){
        // A different picture each time: the store keeps one by its hash.
        await picker.setInputFiles({name:"shot-"+i+".png",mimeType:"image/png",buffer:Buffer.concat([png,Buffer.from([i])])});
        await eventually("attachment "+i+" is a preview",async()=>await dialog.locator("[data-comment-attached]").count()===i,15_000);
      }
      await field.click();
      const one=(await field.boundingBox()).height;
      await field.pressSequentially("typed after three");
      assert(await field.inputValue()==="typed after three","the words are as typed, on one line: "+JSON.stringify(await field.inputValue()));
      assert((await field.boundingBox()).height<=one+2,"the field did not grow with each letter");
      assert(await dialog.locator("[data-comment-attached]").count()===3,"the three attachments are still there");
      await field.press("Enter");
      await eventually("it is sent with its words first and its three pictures",()=>sy("threads","get","--id",thread.id).some(e=>e.type==="message" && e.message.text.startsWith("typed after three\n\n![") && (e.message.text.match(/\(media:/g)||[]).length===3));
    } finally {sy("threads","resolve","--id",thread.id);await context.close();}
  });
  // The owner, 2026-12-09 (page discussion bdk5yypv on #/threads): "there should be no threads page; the page should
  // open to an empty thread and the side panel open". On a desktop the panel is a column beside the thread; on a
  // phone it is a drawer open over the empty thread, and a chosen thread has the window. APP-150 (the owner, the same
  // day: "on mobile drawers should take up the whole page and slide from the right. the ux is like we are sliding to
  // the right and then sliding back to the left"): on a phone the drawer is the whole page, comes in from the right
  // edge and leaves to it, closed by its own back button.
  for (const width of [1440,390]) await test("threads_open_on_an_empty_thread_with_the_panel_open_"+width,async()=>{
    const thread=make("Empty thread fixture "+width);
    let begun;
    const {context,page}=await openPage("#/threads",{signedIn:true});
    try {
      await page.setViewportSize({width,height:844});
      await page.reload();
      const directory=page.locator("[data-surface=threads-page]"), panel=directory.locator("[data-threads-panel]");
      const conversation=page.locator("[data-thread-conversation]"), row=directory.locator(`[data-thread-id="${thread.id}"]`);
      const field=conversation.getByRole("textbox",{name:"New thread"});
      await row.waitFor();
      await conversation.locator("[data-new-thread]").waitFor();
      assert(await conversation.locator("article").count()===0,"the empty thread has nothing above its field");
      assert(await field.count()===1,"its field is there to begin a thread");
      assert(await directory.getAttribute("data-panel")==="open","the panel is open");
      const fits=()=>page.evaluate(()=>{
        const page=document.querySelector("[data-surface=threads-page]");
        return {doc:document.documentElement.scrollWidth-innerWidth,page:page.scrollWidth-page.clientWidth};
      });
      let wide=await fits();
      assert(wide.doc<=0 && wide.page<=0,"nothing scrolls sideways: "+JSON.stringify(wide));
      const p=await panel.boundingBox(), c=await conversation.boundingBox();
      if(width>760) assert(p.x>=0 && p.x+p.width<=c.x+1 && c.width>600,"the panel is a column beside the thread: "+JSON.stringify({p,c}));
      else {
        const bar=await page.locator("[data-surface=app-top]").boundingBox(), frame=await directory.boundingBox();
        assert(Math.abs(p.x)<=1 && Math.abs(p.width-width)<=1 && Math.abs(p.y-frame.y)<=1 && Math.abs(p.height-frame.height)<=1 && p.y+p.height<=bar.y+1,"the drawer is the whole page above the bar: "+JSON.stringify({p,frame,bar}));
        assert(await directory.getByRole("button",{name:"Close conversations"}).isVisible(),"its back button is at its top");
      }
      if(process.env.SHOTS_DIR)await page.screenshot({path:process.env.SHOTS_DIR+"/threads-empty-"+width+".png"});
      // Choosing a thread opens it; on a phone the drawer gives it the window, leaving to the right.
      const out=await slide(page,"[data-threads-panel]",()=>row.locator("a").click());
      if(width<=760){
        assert(leftToTheRight(out,width),"the drawer leaves to the right: "+JSON.stringify(out));
        assert(sideways(out)<=0,"nothing scrolls sideways as it goes: "+JSON.stringify(out));
      }
      await conversation.locator("article").getByText(thread.text,{exact:true}).waitFor();
      assert(new URLSearchParams(new URL(page.url()).hash.split("?")[1]).get("thread")===thread.id,"the address names the thread");
      assert(await directory.getAttribute("data-panel")===(width>760?"open":"closed"),"the panel after a choice");
      // Nothing sits under the bottom navigation.
      const bar=await page.locator("[data-surface=app-top]").boundingBox(), send=await conversation.getByRole("button",{name:"Send reply"}).boundingBox();
      const frame=await directory.boundingBox();
      if(width<=760)assert(frame.y+frame.height<=bar.y+1 && send.y+send.height<=bar.y,"the thread ends above the bottom bar: "+JSON.stringify({frame,send,bar}));
      if(process.env.SHOTS_DIR)await page.screenshot({path:process.env.SHOTS_DIR+"/threads-chosen-"+width+".png"});
      // A link to it opens it, the panel as a reader would have it.
      const deep=await context.newPage();
      await deep.setViewportSize({width,height:844});
      await deep.goto(page.url());
      await deep.locator("[data-thread-conversation] article").getByText(thread.text,{exact:true}).waitFor();
      assert(await deep.locator("[data-surface=threads-page]").getAttribute("data-panel")===(width>760?"open":"closed"),"a thread's link keeps the panel");
      await deep.close();
      // The empty thread again (the panel's New thread), and its first message begins a thread.
      if(width<=760){
        const back=await slide(page,"[data-threads-panel]",()=>conversation.getByRole("button",{name:"Show conversations"}).click());
        assert(cameFromTheRight(back,width),"the drawer comes in from the right: "+JSON.stringify(back));
        assert(sideways(back)<=0,"nothing scrolls sideways as it comes: "+JSON.stringify(back));
        assert(await page.evaluate(()=>document.activeElement?.getAttribute("aria-label"))==="Close conversations","the focus goes to the drawer's back button");
        if(process.env.SHOTS_DIR)await page.screenshot({path:process.env.SHOTS_DIR+"/threads-drawer-again-"+width+".png"});
      }
      await panel.getByRole("link",{name:"New thread"}).click();
      await conversation.locator("[data-new-thread]").waitFor();
      assert(!new URL(page.url()).hash.includes("?"),"the empty thread is #/threads itself: "+page.url());
      if(width<=760){
        assert(await directory.getAttribute("data-panel")==="closed","on a phone New thread gives the field the window");
      }
      await field.fill("A thread begun on Threads "+width);
      await field.press("Enter");
      await conversation.locator("article").getByText("A thread begun on Threads "+width,{exact:true}).waitFor();
      begun=new URLSearchParams(new URL(page.url()).hash.split("?")[1]).get("thread");
      assert(begun,"the address names the new thread: "+page.url());
      const made=sy("threads","get","--id",begun).find(e=>e.thread).thread;
      assert(made.anchor.route==="#/threads" && made.text==="A thread begun on Threads "+width,"a page discussion on Threads itself: "+JSON.stringify(made));
      if(width<=760)await conversation.getByRole("button",{name:"Show conversations"}).click();
      await directory.locator(`[data-thread-id="${begun}"]`).waitFor();
      if(width<=760){
        await eventually("the drawer is in",async()=>panel.evaluate(p=>p.getAnimations().length===0 && Math.round(p.getBoundingClientRect().left)===0),3000);
        const shut=await slide(page,"[data-threads-panel]",()=>directory.getByRole("button",{name:"Close conversations"}).click());
        assert(await directory.getAttribute("data-panel")==="closed" && leftToTheRight(shut,width),"its back button closes it, to the right: "+JSON.stringify(shut));
        assert(await page.evaluate(()=>document.activeElement?.getAttribute("aria-label"))==="Show conversations","the focus goes back to what opened it");
        // Escape closes it too.
        await conversation.getByRole("button",{name:"Show conversations"}).click();
        await eventually("open again",async()=>await directory.getAttribute("data-panel")==="open");
        await page.keyboard.press("Escape");
        await eventually("Escape closes it",async()=>await directory.getAttribute("data-panel")==="closed" && !(await panel.isVisible()),3000);
      }
      assert(await conversation.getByRole("textbox",{name:"Reply"}).count()===1,"it is answered as any thread");
      await conversation.getByRole("button",{name:"Conversation details"}).click();
      assert(await conversation.getByRole("link",{name:"Open original location"}).count()===0,"it has no other place to link to");
      assert(await page.locator(`[data-mark-id="${begun}"]`).count()===0,"no pin is put on the page");
      wide=await fits();
      assert(wide.doc<=0 && wide.page<=0,"nothing scrolls sideways after: "+JSON.stringify(wide));
      if(process.env.SHOTS_DIR)await page.screenshot({path:process.env.SHOTS_DIR+"/threads-begun-"+width+".png"});
    } finally {
      sy("threads","resolve","--id",thread.id);
      if(begun)sy("threads","resolve","--id",begun);
      await context.close();
    }
  });
  // The owner, 2026-12-09 (APP-154, on #/threads): "we want to be able to close threads". The open thread's header
  // closes it for everyone: it leaves the list on every open page and this page shows the empty thread, which offers
  // it back. A closed thread read by its link says so and reopens from its header. The service lists no closed page
  // threads (`threads.list` answers `resolved=0` alone), so the panel has no closed list.
  for (const width of [1440,390]) await test("a_thread_is_closed_from_its_header_and_reopened_"+width,async()=>{
    const thread=make("Close fixture "+width+" "+Date.now());
    const {context,page}=await openPage("#/threads?thread="+thread.id,{signedIn:true});
    const other=await context.newPage();
    try {
      await page.setViewportSize({width,height:844});await other.setViewportSize({width:1440,height:900});
      await page.reload();
      await other.goto(page.url().split("#")[0]+"#/threads");
      const directory=page.locator("[data-surface=threads-page]"), conversation=page.locator("[data-thread-conversation]");
      const row=(p)=>p.locator(`[data-surface=threads-page] [data-thread-id="${thread.id}"]`);
      await conversation.locator("article").getByText(thread.text,{exact:true}).waitFor();
      await row(other).waitFor();
      const close=conversation.getByRole("button",{name:"Close thread"});
      await close.waitFor();
      const box=await close.boundingBox(), head=await conversation.locator("header").boundingBox();
      assert(box.height>=(width<=760?44:36)-0.5 && box.x+box.width<=head.x+head.width+0.5,"the close control is in the header, a full target: "+JSON.stringify({box,head}));
      const fits=()=>page.evaluate(()=>{const p=document.querySelector("[data-surface=threads-page]");return {doc:document.documentElement.scrollWidth-innerWidth,page:p.scrollWidth-p.clientWidth};});
      let wide=await fits();assert(wide.doc<=0 && wide.page<=0,"nothing scrolls sideways: "+JSON.stringify(wide));
      if(process.env.SHOTS_DIR)await page.screenshot({path:process.env.SHOTS_DIR+"/threads-close-control-"+width+".png"});
      await close.click();
      await conversation.locator("[data-new-thread]").waitFor();
      assert(!new URL(page.url()).hash.includes("?"),"the empty thread takes its place: "+page.url());
      assert(sy("threads","get","--id",thread.id).find(e=>e.thread).thread.resolved===true,"the service holds it closed");
      await row(other).waitFor({state:"detached"});
      if(width<=760)await conversation.getByRole("button",{name:"Show conversations"}).click();
      await row(page).waitFor({state:"detached"});
      // APP-150: on a phone the drawer is the whole page; its back button closes it, and it slides out to the right.
      if(width<=760){await directory.getByRole("button",{name:"Close conversations"}).click();await eventually("the drawer closes",async()=>await directory.getAttribute("data-panel")==="closed" && !(await directory.locator("[data-threads-panel]").isVisible()));}
      const notice=conversation.locator("[data-closed-notice]");
      assert((await notice.innerText()).includes(thread.text),"the empty thread says which thread was closed");
      if(process.env.SHOTS_DIR){await page.waitForTimeout(800);}if(process.env.SHOTS_DIR)await page.screenshot({path:process.env.SHOTS_DIR+"/threads-closed-notice-"+width+".png"});
      // Its link reads it as closed, with Reopen in the header and no field to answer it.
      await page.goto(page.url().split("#")[0]+"#/threads?thread="+thread.id);
      await conversation.locator("article").getByText(thread.text,{exact:true}).waitFor();
      await conversation.locator("[data-thread-closed]").waitFor();
      assert(await conversation.getByRole("textbox",{name:"Reply"}).count()===0,"a closed thread has no field");
      const reopen=conversation.getByRole("button",{name:"Reopen"});
      const rb=await reopen.boundingBox();assert(rb.height>=(width<=760?44:36)-0.5,"Reopen is a full target: "+JSON.stringify(rb));
      if(process.env.SHOTS_DIR){await page.waitForTimeout(800);}if(process.env.SHOTS_DIR)await page.screenshot({path:process.env.SHOTS_DIR+"/threads-closed-thread-"+width+".png"});
      await reopen.click();
      await conversation.getByRole("textbox",{name:"Reply"}).waitFor();
      await row(other).waitFor();
      assert(sy("threads","get","--id",thread.id).find(e=>e.thread).thread.resolved===false,"the service holds it open again");
      // Closed again, the empty thread's Reopen brings it straight back, open.
      await conversation.getByRole("button",{name:"Close thread"}).click();
      await row(other).waitFor({state:"detached"});
      await conversation.locator("[data-closed-notice]").getByRole("button",{name:"Reopen"}).click();
      await conversation.locator("article").getByText(thread.text,{exact:true}).waitFor();
      await conversation.getByRole("textbox",{name:"Reply"}).waitFor();
      assert(new URLSearchParams(new URL(page.url()).hash.split("?")[1]).get("thread")===thread.id,"reopened, it is the open thread again");
      await row(other).waitFor();
      wide=await fits();assert(wide.doc<=0 && wide.page<=0,"nothing scrolls sideways after: "+JSON.stringify(wide));
      assert(await page.locator("[data-failure]").count()===0,"the page raised no fault");
    } finally {
      sy("threads","resolve","--id",thread.id);
      await context.close();
    }
  });
  // APP-154: a note's passage thread and a canvas comment close from the same header, each as its kind keeps it
  // (`notes.resolve`; `menger.resolved.<pin>` and its marking through `threads.canvas`), and reopen.
  await test("a_note_thread_and_a_canvas_comment_close_from_the_header",async()=>{
    const note=sy("notes","create","--title","Close kinds fixture","--body","A note with a passage and a canvas.").find(e=>e.note).note.id;
    const pin="close-kinds", mark="close-kinds-ink";
    const canvasPatch=(value)=>{const file=path.join(server.work,"threads-close-kinds.json");fs.writeFileSync(file,JSON.stringify(value));sy("threads","canvas","--id",note,"--patch","@"+file);};
    sy("notes","props","--id",note,"--patch",JSON.stringify({"menger.canvas":{frames:[]}}));
    canvasPatch({["menger.ink."+mark]:{points:[[1,1],[2,2]]},["menger.comment."+pin]:{x:40,y:40,mark,text:"Close kinds: the canvas comment",by:"Reviewer",at:Date.now()}});
    const passage=sy("notes","ask","--id",note,"--from","0","--to","6","--text","Close kinds: the passage thread?").find(e=>e.thread).thread.thread;
    const {context,page}=await openPage("#/threads",{signedIn:true});
    try {
      await page.setViewportSize({width:1440,height:900});
      const directory=page.locator("[data-surface=threads-page]"), conversation=page.locator("[data-thread-conversation]");
      const props=()=>sy("notes","slot","--id",note).find(e=>e.slot).slot.props;
      for (const [text,closed] of [["Close kinds: the passage thread?",()=>!!sy("notes","threads","--id",note).find(e=>e.thread?.thread===passage).thread.resolved],
                                   ["Close kinds: the canvas comment",()=>!!props()["menger.resolved."+pin] && !!props()["menger.resolved."+mark]]]) {
        const row=directory.getByRole("link",{name:new RegExp(text.replace(/[?:]/g,"."))});
        await row.click();
        await conversation.locator("article").getByText(text,{exact:true}).waitFor();
        await conversation.getByRole("button",{name:"Close thread"}).click();
        await conversation.locator("[data-new-thread]").waitFor();
        await row.waitFor({state:"detached"});
        assert(closed()===true,"the service holds it closed: "+text);
        await conversation.locator("[data-closed-notice]").getByRole("button",{name:"Reopen"}).click();
        await conversation.getByRole("textbox",{name:"Reply"}).waitFor();
        await row.waitFor();
        assert(closed()===false,"reopened: "+text);
      }
      assert(await page.locator("[data-failure]").count()===0,"the page raised no fault");
    } finally {
      sy("notes","delete","--id",note);
      await context.close();
    }
  });
  // The owner, 2026-12-09 (APP-151): "comments still slide around the threads page. they don't stay pinned to
  // where they were left". Then, of the mark that followed its row from a layer above the page (APP-153): "it's a
  // curios little character. might not be suitable for our ui". A comment on a row is a mark in the row: a child
  // of it, at the one place every row shares, scrolled and clipped by the browser; the layer above the page
  // draws none for it, and still draws a comment on anything that is not a row.
  await test("a_comment_left_on_a_threads_row_is_a_mark_in_that_row",async()=>{
    const otherKey=path.join(server.work,"threads-pinned.key"), otherSession=path.join(server.work,"threads-pinned.session");
    sy("members","grant","--principal",makeKey(otherKey),"--scope","*","--role","editor");
    await writeSession(`ws://127.0.0.1:${server.ws}`,otherKey,otherSession,"pinner");
    const other=(...a)=>synapse(server,otherSession,...a);
    const rises=make("Pinned fixture: the row that rises");
    const fillers=Array.from({length:14},(_,i)=>make("Pinned fixture: a row between "+(i+1)));
    const kept=make("Pinned fixture: the row commented on, with words enough to reach the far edge of its row and wrap onto a second line");
    const old=sy("threads","create","--anchor.route","#/threads","--anchor.path","page-threads > section","--anchor.fx","0.5","--anchor.fy","0.5",
      "--text","Whole page fixture: kept before rows named themselves").find(e=>e.thread).thread;
    const text="Row mark "+Date.now();
    let left=null, second=null, whole=null, arrives=null;
    const {context,page}=await openPage("#/threads",{signedIn:true});
    try {
      await page.setViewportSize({width:1440,height:900});
      const directory=page.locator("[data-surface=threads-page]"), menu=page.locator("[data-ticket-menu]");
      const ids=()=>directory.locator("li[data-thread-id]").evaluateAll(els=>els.map(e=>e.dataset.threadId));
      const row=id=>directory.locator(`li[data-thread-id="${id}"]`);
      await row(kept.id).waitFor();await row(rises.id).waitFor();
      await eventually("the rows have settled",async()=>row(kept.id).evaluate(el=>!el.getAnimations().length));
      // Left on the words of the row, a third of the way along.
      const words=await row(kept.id).locator(".text").boundingBox();
      await page.mouse.click(words.x+words.width/3,words.y+words.height/2,{button:"right"});
      await menu.getByRole("menuitem",{name:"Add comment…"}).click();
      await menu.getByRole("textbox").fill(text);
      await menu.getByRole("button",{name:"Post comment"}).click();
      await eventually("the comment was posted",async()=>(left=sy("threads","list","--route","#/threads").find(e=>e.thread?.text===text)?.thread ?? null)!==null);
      const said=()=>" (anchor "+JSON.stringify(left.anchor)+")";
      assert(left.anchor.path.includes(kept.id) && left.anchor.fx>0 && left.anchor.fx<1,"the point inside the row is still kept"+said());
      const mark=page.locator('[data-mark-id="'+left.id+'"]'), oldMark=page.locator('[data-mark-id="'+old.id+'"]');
      // Where the mark is: the row that holds it, and its middle from that row's right edge and top; null when
      // no row holds it. `floating`: how many marks the layer above the page draws for this comment.
      const where=(mid=left.id)=>page.evaluate(mid=>{
        const m=document.querySelector('[data-mark-id="'+mid+'"]'), li=m?.closest("li[data-thread-id]");
        const floating=document.querySelectorAll('[data-comment-overlay] [data-mark-id="'+mid+'"]').length;
        if(!li)return {row:null,floating};
        const b=m.getBoundingClientRect(), r=li.getBoundingClientRect();
        return {row:li.dataset.threadId,floating,right:r.right-(b.left+b.width/2),down:(b.top+b.height/2-r.top)/r.height,inside:b.left>=r.left && b.right<=r.right && b.top>=r.top-1 && b.bottom<=r.bottom+1,
          look:getComputedStyle(m,"::after").backgroundColor+" "+getComputedStyle(m,"::after").width};
      },mid);
      const settled=async()=>{
        await eventually("the list is still",async()=>directory.evaluate(el=>!el.getAnimations({subtree:true}).length));
        await page.evaluate(()=>new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>requestAnimationFrame(done)))));
      };
      await eventually("the mark is drawn in its row"+said(),async()=>(await where()).row===kept.id);
      await row(left.id).waitFor();await settled();
      const first=await where();
      assert(first.row===kept.id && first.inside && first.floating===0,"the mark is a child of its row, and the layer above the page draws none for it: "+JSON.stringify(first));
      assert(Math.abs(first.down-.5)<.02 && first.right>4 && first.right<34,"the mark is at the row's right edge, half way down: "+JSON.stringify(first));
      // The row's words make room for it.
      assert(await row(kept.id).evaluate(li=>{const m=li.querySelector("[data-row-comment-mark]").getBoundingClientRect();
        return [...li.querySelectorAll(".meta > *, .text, .source")].every(n=>n.getBoundingClientRect().right<=m.left+6);}),"the row's words stop before the mark");
      // The floating mark's look, the square of the accent.
      assert(/^rgb\(47, 79, 208\) 11px$/.test(first.look) || /^rgb\(157, 177, 255\) 11px$/.test(first.look),"the mark is the accent's square, the floating mark's size: "+first.look);
      // The browser scrolls it: the row and its mark have moved together before any script could place one.
      const moved=await directory.locator("[data-threads-panel]").evaluate((panel,[mid,rid])=>{
        const m=document.querySelector('[data-mark-id="'+mid+'"]'), li=document.querySelector('li[data-thread-id="'+rid+'"]');
        const before=[m.getBoundingClientRect().top,li.getBoundingClientRect().top];
        panel.scrollTop+=37;
        const after=[m.getBoundingClientRect().top,li.getBoundingClientRect().top];
        const by=panel.scrollTop;panel.scrollTop=0;
        return {by,mark:before[0]-after[0],row:before[1]-after[1]};
      },[left.id,kept.id]);
      assert(moved.by>0 && Math.abs(moved.mark-moved.by)<.01 && Math.abs(moved.row-moved.by)<.01,"scrolling the list moves the mark with its row, at once: "+JSON.stringify(moved));
      // A thread arrives and another is answered above: the mark is in its row wherever that row goes.
      arrives=make("Pinned fixture: a thread that arrives");
      await row(arrives.id).waitFor();await settled();
      await page.waitForTimeout(20);
      assert(other("threads","reply","--id",rises.id,"--text","Pinned fixture: an answer that reorders the list").some(e=>e.type==="message"),"the other reader's reply");
      await eventually("the answered thread is above the commented one",async()=>{const now=await ids();return now.indexOf(rises.id)>=0 && now.indexOf(rises.id)<now.indexOf(kept.id);});
      await settled();
      const after=await where();
      assert(after.row===kept.id && Math.abs(after.right-first.right)<.5 && Math.abs(after.down-first.down)<.02 && after.floating===0,"after the reorder the mark is in the same row at the same place: "+JSON.stringify([first,after]));
      // Its click opens the thread, and its menu is the thread's.
      const dialog=page.locator("[data-page-thread]");
      await mark.click();await dialog.getByText(text,{exact:true}).waitFor();
      assert(new URL(page.url()).hash==="#/threads","opening the mark's thread leaves the page where it is: "+page.url());
      await dialog.getByRole("button",{name:"Close thread"}).click();await dialog.waitFor({state:"detached"});
      await mark.click({button:"right"});
      await menu.getByRole("menuitem",{name:"Copy thread link"}).waitFor();
      assert((await menu.getByRole("menuitem",{name:"Open in Threads"}).getAttribute("href"))==="#/threads?thread="+left.id,"the mark's menu is its own thread's, not the row's");
      await page.keyboard.press("Escape");await menu.waitFor({state:"detached"});
      // Two comments on one row: one mark that says two, and a click on it opens each in turn.
      second=sy("threads","create","--anchor.route","#/threads","--anchor.path",left.anchor.path,"--anchor.fx","0.9","--anchor.fy","0.1","--text","Row mark, the second").find(e=>e.thread).thread;
      const both=row(kept.id).locator("[data-row-comment-mark]");
      await eventually("the row's one mark says two",async()=>await both.count()===1 && await both.getAttribute("data-count")==="2");
      assert((await both.getAttribute("data-mark-ids")).split(" ").sort().join()===[left.id,second.id].sort().join() && await both.evaluate(el=>getComputedStyle(el,"::after").content)==='"2"',"one mark for both, drawn as 2");
      assert(await page.locator('[data-comment-overlay] [data-page-comment-mark]').evaluateAll((els,ids)=>els.every(e=>!ids.includes(e.dataset.markId)),[left.id,second.id]),"neither is drawn above the page");
      const opened=[];
      for(let i=0;i<2;i++){
        await both.click();
        await eventually("a thread of the row opens",async()=>await dialog.count()===1 && !opened.includes(await dialog.locator("article").first().innerText()));
        opened.push(await dialog.locator("article").first().innerText());
      }
      assert(opened.some(t=>t.includes(text)) && opened.some(t=>t.includes("Row mark, the second")),"the mark reaches both comments: "+JSON.stringify(opened));
      await page.keyboard.press("Escape");await dialog.waitFor({state:"detached"});
      sy("threads","resolve","--id",second.id);second=null;
      await eventually("one comment again, the mark says no number",async()=>await both.count()===1 && await both.getAttribute("data-count")===null);
      if(process.env.SHOTS_DIR){
        await eventually("the thread's window has gone, and its fading copy",async()=>await dialog.count()===0 && await page.locator("[data-still=ghost]").count()===0);
        await page.evaluate(()=>{document.activeElement?.blur();document.querySelector("[data-threads-panel]").scrollTop=0;});
        await page.mouse.move(900,500);
        await page.screenshot({path:process.env.SHOTS_DIR+"/threads-row-mark-1440.png"});
      }
      await page.reload();await row(kept.id).waitFor();
      await eventually("on the next visit the mark is in the same row"+said(),async()=>{const at=await where();return at.row===kept.id && Math.abs(at.right-first.right)<.5 && at.floating===0;});
      // A comment kept on the page's whole section is no row's: the layer above the page still draws it.
      await oldMark.waitFor();
      assert(await oldMark.evaluate(el=>{const m=el.getBoundingClientRect(), r=document.querySelector("page-threads > section").getBoundingClientRect();
        const x=m.left+m.width/2, y=m.top+m.height/2;return !!el.closest("[data-comment-overlay]") && !el.closest("li") && x>=r.left && x<=r.right && y>=r.top && y<=r.bottom;}),"the earlier comment keeps its floating mark on the page");
      // A phone: the mark is in the row, the row's words are still on it, nothing scrolls sideways, and the
      // thread opens as the whole window.
      await page.setViewportSize({width:390,height:844});
      await eventually("at 390 wide the mark is in the same row"+said(),async()=>{const at=await where();return at.row===kept.id && at.inside && at.floating===0 && Math.abs(at.right-first.right)<.5;});
      await settled();
      const narrow=await row(kept.id).evaluate(li=>{const m=li.querySelector("[data-row-comment-mark]").getBoundingClientRect(), t=li.querySelector(".text").getBoundingClientRect(), panel=li.closest("[data-threads-panel]");
        return {words:t.width,clear:t.right<=m.left+6,onScreen:m.left>=0 && m.right<=innerWidth,sideways:Math.max(document.documentElement.scrollWidth-innerWidth,panel.scrollWidth-panel.clientWidth)};});
      assert(narrow.words>150 && narrow.clear && narrow.onScreen && narrow.sideways<=0,"at 390 the row keeps its words beside the mark and nothing scrolls sideways: "+JSON.stringify(narrow));
      if(process.env.SHOTS_DIR)await page.screenshot({path:process.env.SHOTS_DIR+"/threads-row-mark-390.png"});
      await mark.click();
      const chat=page.locator("[data-comment-chat]");
      await chat.getByText(text,{exact:true}).first().waitFor();
      await chat.evaluate(el=>Promise.all(el.getAnimations().map(a=>a.finished)));
      const full=await chat.boundingBox();
      assert(full.x<=1 && full.y<=1 && full.width>=389 && full.height>=800,"on a phone the mark's thread is the whole window: "+JSON.stringify(full));
      await chat.getByRole("button",{name:/close/i}).first().click();await chat.waitFor({state:"detached"});
      await page.setViewportSize({width:1440,height:900});
      await eventually("wide again, the mark is where it was"+said(),async()=>{const at=await where();return at.row===kept.id && Math.abs(at.right-first.right)<.5;});
      // The row filtered out: no mark anywhere, and the comment is still a thread in the list.
      await directory.getByRole("searchbox").fill("Row mark");
      await row(left.id).waitFor();await row(kept.id).waitFor({state:"detached"});
      await settled();
      assert(await mark.count()===0,"no mark is drawn for a row that is not on the page");
      assert((await ids()).includes(left.id),"the comment is still listed in Threads");
      await directory.getByRole("searchbox").fill("");
      await eventually("the row back, the mark is in it again"+said(),async()=>(await where()).row===kept.id);
      await settled();
      // Dragged onto another row, the comment is that row's.
      const target=fillers.at(-2), from=await mark.boundingBox(), to=await row(target.id).locator(".text").boundingBox();
      await page.mouse.move(from.x+from.width/2,from.y+from.height/2);await page.mouse.down();
      await page.mouse.move(to.x+to.width/2,to.y+to.height/2,{steps:8});
      assert(await page.locator("[data-comment-overlay] [data-row-mark-moving]").count()===1,"the mark is seen under the pointer while it is dragged");
      await page.mouse.up();
      await eventually("the comment is the other row's",async()=>sy("threads","get","--id",left.id).find(r=>r.thread).thread.anchor.path.includes(target.id));
      await eventually("and that row draws its mark",async()=>{const at=await where();return at.row===target.id && at.floating===0 && Math.abs(at.right-first.right)<.5;});
      assert(await dialog.count()===0 && await page.locator("[data-row-mark-moving]").count()===0,"the drop opens no thread and leaves nothing under the pointer");
      // The whole page picked to comment on: the comment is on the row drawn under its middle, never a share of
      // a list that grows.
      await row(kept.id).locator(".text").click({button:"right"});
      await menu.getByRole("menuitem",{name:"Pick an element to comment on…"}).click();
      const picker=page.locator("[data-element-picker]");
      for(let i=0;i<12 && !(await picker.locator("span").first().innerText()).includes("· Threads");i++)await page.keyboard.press("ArrowUp");
      assert((await picker.locator("span").first().innerText()).includes("· Threads"),"the picker reached the page's section");
      const under=await page.evaluate(()=>{const r=document.querySelector("page-threads > section").getBoundingClientRect();
        return document.elementsFromPoint(r.left+r.width/2,r.top+r.height/2).find(n=>!n.closest("[data-element-picker],[data-comment-overlay]"))?.closest("li[data-thread-id]")?.dataset.threadId ?? null;});
      await page.keyboard.press("Enter");
      const pageText="Page mark "+Date.now();
      await menu.getByRole("textbox").fill(pageText);
      await menu.getByRole("button",{name:"Post comment"}).click();
      await eventually("the page's comment was posted",async()=>(whole=sy("threads","list","--route","#/threads").find(e=>e.thread?.text===pageText)?.thread ?? null)!==null);
      assert(under ? whole.anchor.path.includes(under) : whole.anchor.path==="page-threads > section","a comment on the whole page is on the row under it ("+under+"): "+JSON.stringify(whole.anchor));
      assert(await page.locator("[data-failure]").count()===0,"the page raised no fault");
    } finally {
      for(const t of [rises,...fillers,kept,old,left,second,whole,arrives])if(t)sy("threads","resolve","--id",t.id);
      await context.close();
    }
  });
  // The owner, 2026-12-08 (canvas chat ff5b9bdb on note 540tjd3a): "threads should be organized by last response,
  // and should have a marker when there is a message the user hasn't read". Ordered by each conversation's newest
  // message; unread is kept per browser and principal, from the first time Threads is opened there.
  await test("threads_are_ordered_by_their_last_message_and_mark_what_the_reader_has_not_seen",async()=>{
    const otherKey=path.join(server.work,"threads-other.key"), otherSession=path.join(server.work,"threads-other.session");
    sy("members","grant","--principal",makeKey(otherKey),"--scope","*","--role","editor");
    await writeSession(`ws://127.0.0.1:${server.ws}`,otherKey,otherSession,"scribe");
    const other=(...a)=>synapse(server,otherSession,...a);
    const older=make("Order fixture: the older page thread");
    const note=sy("notes","create","--title","Order fixture note","--body","A note with a canvas comment.").find(e=>e.note).note.id;
    sy("notes","props","--id",note,"--patch",JSON.stringify({"menger.canvas":{frames:[]}}));
    const pin="order-check";
    const canvasPatch=(value)=>{const file=path.join(server.work,"threads-order.json");fs.writeFileSync(file,JSON.stringify(value));sy("threads","canvas","--id",note,"--patch","@"+file);};
    canvasPatch({["menger.comment."+pin]:{x:40,y:40,text:"Order fixture: the canvas comment",by:"Reviewer",at:Date.now()}});
    const {context,page}=await openPage("#/threads",{signedIn:true});
    try {
      const directory=page.locator("[data-surface=threads-page]");
      await directory.getByRole("searchbox").fill("Order fixture");
      const ids=()=>directory.locator("li[data-thread-id]").evaluateAll(els=>els.map(e=>e.dataset.threadId));
      const canvasId=async()=>(await ids()).find(id=>id.includes(pin));
      const unread=id=>directory.locator(`li[data-thread-id="${id}"][data-unread]`);
      await eventually("both fixtures listed",async()=>(await ids()).length===2);
      const cid=await canvasId();
      assert(cid && cid.startsWith(note),"the canvas comment's row: "+JSON.stringify(await ids()));
      assert(JSON.stringify(await ids())===JSON.stringify([cid,older.id]),"newest first before any response: "+JSON.stringify(await ids()));
      assert(await directory.locator("li[data-unread]").count()===0,"what was there before this browser opened Threads is not marked");
      // Another reader answers the older thread: it rises to the top and is marked unread.
      await page.waitForTimeout(20);
      assert(other("threads","reply","--id",older.id,"--text","Order fixture: an answer from someone else").some(e=>e.type==="message"),"the other reader's reply");
      await eventually("the answered thread is first",async()=>(await ids())[0]===older.id);
      await unread(older.id).waitFor();
      assert(await unread(older.id).locator("[data-unread-marker]").isVisible(),"the marker is drawn");
      assert(/^last reply \S/.test(await unread(older.id).locator("[data-last-by]").innerText()),"the row says who answered last");
      assert((await directory.locator(".count").innerText()).includes("1 unread"),"the count says how many are unread");
      // A response in the canvas comment, from someone else: that one is first now, and unread too.
      canvasPatch({["menger.reply."+pin+".r1"]:{text:"Order fixture: a canvas answer",by:"Reviewer",at:Date.now()+5}});
      await eventually("the canvas comment rises",async()=>(await ids())[0]===cid);
      await unread(cid).waitFor();
      if(process.env.SHOTS_DIR)for(const width of [1440,390]){await page.setViewportSize({width,height:844});await page.waitForTimeout(500);await page.screenshot({path:process.env.SHOTS_DIR+"/threads-unread-"+width+".png"});}
      await page.setViewportSize({width:1440,height:900});
      // Opening one reads it; the other stays unread, through a reload.
      await directory.locator(`li[data-thread-id="${cid}"] a`).click();
      await page.locator("[data-thread-conversation] article").getByText("Order fixture: a canvas answer").waitFor();
      await directory.locator(`li[data-thread-id="${cid}"]`).waitFor();
      assert(await unread(cid).count()===0 && await unread(older.id).count()===1,"opened is read; the other is still unread");
      await page.reload();
      await directory.getByRole("searchbox").fill("Order fixture");
      await eventually("after a reload the order holds",async()=>JSON.stringify(await ids())===JSON.stringify([cid,older.id]));
      await unread(older.id).waitFor();
      assert(await unread(cid).count()===0,"what was read stays read after a reload");
      // The reader's own response neither marks it nor leaves it marked.
      await directory.locator(`li[data-thread-id="${older.id}"] a`).click();
      const conversation=page.locator("[data-thread-conversation]");
      await conversation.getByRole("textbox",{name:"Reply"}).fill("Order fixture: my own answer");
      await conversation.getByRole("textbox",{name:"Reply"}).press("Enter");
      await conversation.locator("article").getByText("Order fixture: my own answer").waitFor();
      await eventually("my answer puts it first, unmarked",async()=>(await ids())[0]===older.id && await unread(older.id).count()===0);
      const stored=await page.evaluate(()=>Object.keys(localStorage).filter(k=>k.startsWith("menger.threads.seen.")));
      assert(stored.length===1,"read state is kept per principal in this browser: "+JSON.stringify(stored));
      // Keeping what was read never loops (an earlier draft wrote it on every run of its own effect).
      assert(await page.locator("[data-failure]").count()===0,"the page raised no fault");
    } finally {
      sy("threads","resolve","--id",older.id);
      sy("notes","delete","--id",note);
      await context.close();
    }
  });
};

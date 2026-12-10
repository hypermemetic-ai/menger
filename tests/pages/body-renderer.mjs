import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { devPrincipal } from "../../scripts/throwaway-login.mjs";
import { sentCalls } from "../../scripts/ui-throwaway.mjs";

const fixture = name => fs.readFileSync(new URL("./fixtures/body-renderer/"+name, import.meta.url));
const writes = calls => calls.filter(c => /^(?:tickets\.(?:amend|inputs\.(?:answer|clear))|notes\.(?:props|save)|media\.put)$/.test(c.method));
const reason = "Read-only here. This task has no document to save to.";

export default async function(ctx) {
  const {test, sy, openPage, eventually, session, groupsNow} = ctx;
  const body = fixture("body.md").toString();
  const file = (name, text) => {
    const dest = path.join(path.dirname(session), name);
    fs.writeFileSync(dest, text);
    return "@"+dest;
  };
  await test("a_body_without_providers_keeps_its_controls_and_cannot_write", async () => {
    const text = ["An inline example `- [ ] Example` and BAC-1.", "```md\n- [x] Fenced example\n```",
      "- [ ] First task\n- [x] Second task", "<spec-outline>\n## Tasks\n\n- [x] Held task\n</spec-outline>",
      '<m-input id="why"><m-question>Why now?</m-question></m-input>',
      '<tweet-writer ticket="BAC-1">\nRead these words.\n</tweet-writer>'].join("\n\n");
    const {page,context} = await openPage("#/hello");
    try {
      for (let attempt=0; attempt<2; attempt++) {
        if (attempt) await page.reload();
        await page.locator("header.shell").waitFor();
        const before = (await sentCalls(page)).length;
        await page.evaluate(body => {
          const mark=document.createElement("div");
          mark.id="body-alone";
          mark.dataset.slot="sample";
          mark.dataset.component="body-renderer";
          mark.dataset.body=body;
          document.querySelector("header.shell").after(mark);
        },text);
        const root=page.locator("#body-alone");
        const boxes=root.getByRole("checkbox");
        await eventually("bare and held controls are ready",async()=>await boxes.count()===3);
        for (const [i,label] of ["First task","Second task","Held task"].entries()) {
          const box=boxes.nth(i);
          assert.equal(await box.getAttribute("aria-label"),label);
          assert(await box.isDisabled());
          const initial=await box.getAttribute("aria-checked");
          assert.equal(initial,i===0?"false":"true");
          const id=await box.getAttribute("aria-describedby");
          assert(id);
          const description=page.locator('[id="'+id+'"]');
          assert(await description.isVisible());
          assert.equal(await description.innerText(),reason);
          await box.click({force:true});
          await box.focus();
          await page.keyboard.press("Space");
          assert.equal(await box.getAttribute("aria-checked"),initial);
        }
        await root.getByText("Answers aren’t saved in this view.").waitFor();
        assert(await root.getByRole("textbox",{name:"Why now?"}).isDisabled());
        await root.getByText("Ticket details unavailable here.").first().waitFor();
        assert.equal(await root.locator("[data-pill]").count(),0);
        const writer=root.locator("[data-surface=tweet-writer]");
        assert.equal(await writer.getAttribute("data-where"),"none");
        assert.equal(await writer.locator("textarea").inputValue(),"Read these words.");
        await writer.getByText(/cannot save/).waitFor();
        await root.locator("code").filter({hasText:"- [ ] Example"}).first().waitFor();
        await root.locator("[data-surface=code-card]").filter({hasText:"Fenced example"}).waitFor();
        const calls=(await sentCalls(page)).slice(before);
        // The shell asks who the reader is and what they may author while the page starts; those two
        // reads are its own and can land after `before` is taken. Neither is the body's, neither writes.
        const reads=new Set(["ui.watch","ui.components","ui.history","auth.requires","auth.whoami"]);
        assert.deepEqual(calls.filter(c=>!reads.has(c.method)),[], "a body alone only observes interface metadata");
        assert(!calls.some(c=>c.method==="tickets.list" && JSON.stringify(c.params).includes("BAC-1")));
      }
    } finally { await context.close(); }
  });
  await test("ticket_tasks_and_questions_write_only_to_the_current_ticket", async () => {
    const group=groupsNow().find(g=>g.root);
    const initial=["- [ ] Repeated","-  [ ]   Repeated",
      '<m-decision id="cone"><m-question>Which cone?</m-question><m-option name="Six"></m-option></m-decision>'].join("\n\n");
    const id=sy("tickets","create","--epic",group.epic,"--title","Reading tasks","--body",file("tasks.md",initial)).find(e=>e.ticket).ticket.id;
    const get=()=>sy("tickets","get","--id",id)[0].ticket.body;
    sy("members","grant","--principal",devPrincipal("task-reader"),"--role","viewer","--scope","*");
    const edit=await openPage("#/ticket/"+id), view=await openPage("#/ticket/"+id,{as:"task-reader",signedIn:true});
    const body=p=>p.locator("[data-surface=ticket-body]");
    try {
      const readerTask=body(view.page).getByRole("checkbox",{name:"Repeated"}).last();
      await readerTask.waitFor();
      assert(await readerTask.isDisabled());
      await body(view.page).getByText("Editing access is required to save this ticket.").first().waitFor();
      const task=body(edit.page).getByRole("checkbox",{name:"Repeated"}).last();
      await task.click();
      const changed=initial.replace("-  [ ]","-  [x]");
      await eventually("only the selected marker changed",()=>get()===changed);
      await eventually("reader watches the same checked marker",async()=>await readerTask.getAttribute("aria-checked")==="true");
      const answer=p=>body(p).locator("[data-body-input=cone]");
      assert(await answer(view.page).getByRole("button",{name:"Six"}).isDisabled());
      await answer(edit.page).getByRole("button",{name:"Six"}).click();
      await eventually("the service and the other body have the answer",async()=>
        sy("tickets","inputs","list","--ticket",id).some(e=>e.input?.answer?.value?.option==="Six") &&
        await answer(view.page).getByRole("button",{name:"Six"}).getAttribute("aria-pressed")==="true");
      // Pause the outgoing fresh read after the real click. Another writer changes
      // the source before that read reaches the service, including the other task.
      const newer="Someone else's paragraph.\n\n"+changed;
      await edit.page.evaluate(()=>{
        const send=WebSocket.prototype.send;
        WebSocket.prototype.send=function(data) {
          if(typeof data==="string" && JSON.parse(data)?.params?.method==="tickets.get") {
            WebSocket.prototype.send=send;
            window.resumeTaskRead=()=>send.call(this,data);
          } else send.call(this,data);
        };
      });
      const before=(await sentCalls(edit.page)).length;
      await task.click();
      await edit.page.waitForFunction(()=>!!window.resumeTaskRead,null,{timeout:5000});
      sy("tickets","amend","--id",id,"--body",file("newer.md",newer));
      await edit.page.evaluate(()=>window.resumeTaskRead());
      await body(edit.page).getByRole("alert").filter({hasText:/ticket has changed/}).waitFor({timeout:5000});
      assert.deepEqual(writes((await sentCalls(edit.page)).slice(before)),[]);
      assert.equal(get(),newer);
    } finally {await edit.context.close();await view.context.close();}
  });
  await test("the_same_stored_body_on_the_ticket_and_in_the_chat", async () => {
    const group=groupsNow().find(g=>g.root);
    const raw=body+'\n\n<section style="padding:4px"><h2>Raw kiln sheet</h2></section>';
    const make=(name,text)=>sy("tickets","create","--epic",group.epic,"--parent",group.root,"--title",name,"--body",file("fixture.md",text)).find(e=>e.ticket).ticket.id;
    const ticket=make("Renderer field notes",body), rawTicket=make("Raw renderer field notes",raw);
    const note=sy("notes","create","--title","Renderer field notes").find(e=>e.note).note.id;
    for (const name of ["layout.png","review.webm","voice.wav","layout.pdf","layout.txt"]) {
      const [stored]=sy("media","put","--note",note,"--name",name,"--data",file("attachment",fixture(name).toString("base64")));
      assert(body.includes("media:"+stored.hash));
      for (const id of [ticket,rawTicket]) sy("media","attach","--ticket",id,"--hash",stored.hash);
    }
    const pins={"menger.canvas":{frames:[]}};
    for (const [id,text,y] of [["mixed",body,90],["raw",raw,180]]) pins["menger.comment."+id]={x:50,y,text,by:"builder",at:Date.now()};
    sy("notes","props","--id",note,"--patch",file("pins",JSON.stringify(pins)));
    assert.equal(sy("tickets","get","--id",ticket)[0].ticket.body,body);
    assert.equal(sy("notes","slot","--id",note)[0].slot.props["menger.comment.mixed"].text,body);
    const left=await openPage("#/ticket/"+ticket), right=await openPage("#/note/"+note);
    const t=left.page,c=right.page;
    try {
      // Same phone harness as the survey. The editor suppresses the entire canvas at 760px.
      // Keep that canvas mounted; the chat itself sees the real visual viewport and phone query.
      await c.addInitScript(()=>{
        const match=window.matchMedia.bind(window);
        window.matchMedia=q=>q==="(max-width: 760px)"?{matches:false,media:q,addEventListener(){},removeEventListener(){}}:match(q);
      });
      await c.reload();
      const ticketRoot=t.locator('[data-surface=ticket-body] > [data-body-renderer]');
      const chatRoot=c.locator('[data-chat-words] > [data-body-renderer]');
      const roots=[ticketRoot,chatRoot];
      async function openPin(id) {
        if(await c.locator("[data-comment-chat]").count()) await c.keyboard.press("Escape");
        const pin=c.locator('[data-comment="'+id+'"]');
        if (c.viewportSize().width===390) await pin.evaluate(el=>el.click());
        else await pin.click();
        await chatRoot.waitFor();
      }
      const shots=process.env.APP137_PICTURES;
      const thread=c.locator('[data-slot][data-component=comment-thread]');
      for(const [width,height] of [[1440,900],[390,844]]) {
        await Promise.all([t,c].map(p=>p.setViewportSize({width,height})));
        await t.goto(ctx.server.origin+"/app/#/ticket/"+ticket);
        await openPin("mixed");
        await thread.evaluate(el=>el.removeAttribute("data-artifacts"));
        await eventually("ordinary chat uses artifact boxes",async()=>
          await chatRoot.getByRole("button",{name:"Enlarge mockup",exact:true}).count()===1);
        await ready(roots);
        const code = chatRoot.locator("[data-artifact=code]");
        const copy = await code.getByRole("button",{name:"copy the code"}).boundingBox();
        const enlarge = await code.getByRole("button",{name:"Enlarge code"}).boundingBox();
        assert(copy && enlarge && copy.x + copy.width <= enlarge.x, "Copy and Enlarge have separate targets");
        assert(await ticketRoot.getByRole("checkbox",{name:"Record the reading"}).isEnabled());
        assert(await chatRoot.getByRole("checkbox",{name:"Record the reading"}).isDisabled());
        for(const [root,unbound] of [[ticketRoot,true],[chatRoot,false]]) {
          assert.equal(await root.locator("[data-body-input=q1] button[data-option]").isDisabled(),unbound);
          assert(await root.locator("[data-body-input=decide] button[data-option]").isEnabled());
        }
        if(shots) {
          await ticketRoot.evaluate(el=>el.scrollIntoView({block:"start"}));
          await c.locator("[data-chat-talk]").evaluate(el=>el.scrollTop=0);
          for(const [name,p] of [["ticket",t],["chat",c]]) await p.screenshot({path:path.join(shots,name+"-"+width+"x"+height+".png"),animations:"disabled"});
        }
        for (const root of roots) await root.evaluate(el=>el.style.width="326px");
        for (const presentation of ["flow","boxed"]) {
          await thread.evaluate((el,mode)=>el.dataset.artifacts=mode,presentation);
          await eventually("chat received "+presentation,async()=>JSON.parse(await chatRoot.locator("[data-component=body-content]").getAttribute("data-bounds")).artifacts===presentation);
          await chatRoot.evaluate(el=>el.style.width="326px");
          await ready(roots);
          for(const root of roots) assert.equal(await root.locator("[data-component=body-content] [data-ticket-body]").evaluate(el=>el.getBoundingClientRect().width),326);
          const boxed=presentation==="boxed";
          const kinds=await chatRoot.locator("[data-artifact]").evaluateAll(els=>els.map(el=>el.dataset.artifact));
          assert.deepEqual(kinds,boxed?["table","code","diagram","picture","video","audio","pdf","file","mockup","page","html","live","diagram","diagram"]:[]);
          const snapshots=await Promise.all(roots.map(root=>root.evaluate(bodyTree,{boxed})));
          assert.deepEqual(snapshots[1],snapshots[0],width+"px "+presentation);
          await compareFrames(roots,["Mockup controls","Kiln page","Fenced HTML"]);
        }
        await t.goto(ctx.server.origin+"/app/#/ticket/"+rawTicket);
        await openPin("raw");
        for(const root of roots) await root.evaluate(el=>el.style.width="326px");
        for (const mode of ["boxed","flow"]) {
          await thread.evaluate((el,mode)=>el.dataset.artifacts=mode,mode);
          await eventually("raw frame in "+mode,async()=>JSON.parse(await chatRoot.locator("[data-component=body-content]").getAttribute("data-bounds")).artifacts===mode);
          await chatRoot.evaluate(el=>el.style.width="326px");
          await compareFrames(roots,["Raw kiln sheet"],true);
        }
      }
    } finally {await left.context.close(); await right.context.close();}
  });

  // A body's tables, drawn on the ticket's page as on every body (ticket-view): a table each, of its rows and
  // columns, its header cells `th`; one written straight under a paragraph is a table too; `\|` in code is a
  // pipe in its cell; a table in a spec outline the same. At 1440 a table is as wide as its words, a word never
  // broken inside a cell (a long name in code after its `_` or `::`), and one wider than the column scrolls in
  // its own box; at 390 each row stacks, each cell's words in one box beside its header's. The page never
  // scrolls sideways.
  await test("a_bodys_tables_draw_as_tables_and_fit_the_page", async () => {
    const group=groupsNow().find(g=>g.root);
    const prose="the reading is held for the whole firing and written once a minute, so the log of a twelve hour firing holds seven hundred and twenty rows, each with its zone, its reading and what the kiln was doing then";
    const named="kept::a_second_backend_resolves_to_the_existing_person_after_a_restart";
    const wide=Array.from({length:8},(_,i)=>"c"+(i+1));
    const text=["Before the table.","",
      "| cone | heat |","|---|---|","| six | steady |","| five | rising |","",
      "The kiln log, its rows straight under this line:",
      "| zone | reading | note |","|:--|--:|---|","| Thermocouple | 1200 | "+prose+" |","| Pyrometer | 1185 | `a \\| b` holds a pipe, `"+named+"` a test |","",
      "| "+wide.join(" | ")+" |","|"+wide.map(()=>"---").join("|")+"|","| "+wide.map(c=>"`PlexusProtoWebCodec"+c.toUpperCase()+"`").join(" | ")+" |","",
      "<spec-outline>","## Design","","| part | holds |","|---|---|","| frame | the `codec` and its words |","| store | rows |","</spec-outline>",""].join("\n");
    const id=sy("tickets","create","--epic",group.epic,"--parent",group.root,"--title","Tables in a body","--body",file("tables.md",text)).find(e=>e.ticket).ticket.id;
    const {page,context}=await openPage("#/ticket/"+id);
    try {
      for (const [width,height] of [[1440,900],[390,844]]) {
        await page.setViewportSize({width,height});
        const body=page.locator("[data-surface=ticket-body]");
        await eventually("four tables at "+width,async()=>await body.locator("table").count()===4 &&
          await body.locator("[data-surface=spec-outline] table").count()===1,15000);
        await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))));
        const seen=await body.evaluate((root)=>{
          const lines=(el)=>{ const r=document.createRange(); r.selectNodeContents(el); return new Set([...r.getClientRects()].map(x=>Math.round(x.top))).size; };
          const column=root.getBoundingClientRect();
          return {
            page:document.documentElement.scrollWidth, window:innerWidth,
            paragraphs:[...root.querySelectorAll("p")].map(p=>p.textContent.trim()).filter(t=>/^(Before|The kiln log)/.test(t)),
            tables:[...root.querySelectorAll("table")].map(t=>({
              rows:t.rows.length, cols:[...t.rows].map(r=>r.cells.length), heads:[...t.querySelectorAll("thead th")].map(th=>th.textContent.trim()),
              tds:t.querySelectorAll("thead td").length, inSpec:!!t.closest("[data-surface=spec-outline]"),
              scrolls:t.scrollWidth>t.clientWidth+1, overflow:getComputedStyle(t).overflowX,
              right:t.getBoundingClientRect().right, column:column.right,
              code:[...t.querySelectorAll("td code")].map(c=>c.textContent),
              zone:[...t.querySelectorAll("td")].filter(td=>/^(Thermocouple|Pyrometer)$/.test(td.textContent.trim())).map(lines),
              stacked:[...t.querySelectorAll("td[data-label]")].map(td=>({label:getComputedStyle(td,"::before").content, display:getComputedStyle(td).display,
                boxes:td.children.length, whole:td.firstElementChild?.matches(".td-v") && td.firstElementChild.textContent===td.textContent}))
            }))
          };
        });
        const at=width+": ";
        assert(seen.page<=seen.window, at+"the page scrolls sideways: "+seen.page+" > "+seen.window);
        assert.deepEqual(seen.paragraphs,["Before the table.","The kiln log, its rows straight under this line:"], at+"the paragraphs stay paragraphs");
        const [simple,log,wideT,spec]=[seen.tables[0],seen.tables[1],seen.tables[2],seen.tables.find(t=>t.inSpec)];
        assert.deepEqual([simple.rows,simple.cols,simple.heads],[3,[2,2,2],["cone","heat"]], at+"the simple table "+JSON.stringify(simple));
        assert.deepEqual([log.rows,log.cols,log.heads],[3,[3,3,3],["zone","reading","note"]], at+"the table under a paragraph "+JSON.stringify(log));
        assert.deepEqual(log.code,["a | b",named], at+"an escaped pipe in code is a pipe in its cell");
        assert.deepEqual([wideT.rows,wideT.heads],[2,wide], at+"the wide table "+JSON.stringify(wideT.heads));
        assert.deepEqual([spec.rows,spec.cols,spec.heads],[3,[2,2,2],["part","holds"]], at+"the spec outline's table");
        assert(seen.tables.every(t=>t.tds===0), at+"every header cell is a th");
        for (const t of seen.tables) assert(t.right<=t.column+1, at+"a table ends past the body: "+t.right+" > "+t.column);
        if (width===1440) {
          assert(wideT.scrolls && /auto|scroll/.test(wideT.overflow), at+"the wide table scrolls in its own box: "+JSON.stringify(wideT));
          assert(!simple.scrolls && !log.scrolls && !spec.scrolls, at+"a table that fits does not scroll");
          assert.deepEqual(log.zone,[1,1], at+"a short column's words are never broken to fit a long one");
        } else {
          const cells=seen.tables.flatMap(t=>t.stacked);
          assert(cells.length>=10, at+"the cells are labelled by their headers: "+cells.length);
          for (const c of cells) assert(c.display==="grid" && c.boxes===1 && c.whole && c.label!=="none", at+"a stacked cell is its header and one box of its words: "+JSON.stringify(c));
        }
      }
    } finally {await context.close();}
  });

  async function ready(roots) {
    for(const root of roots) {
      await root.locator("img[alt='Layout review']").last().evaluate(img=>img.decode());
      await root.locator('[data-surface=mermaid-diagram][data-state=drawn] svg').waitFor({state:"attached"});
      await root.locator('[data-surface=code-card] .tok-keyword').filter({hasText:"const"}).first().waitFor({state:"attached"});
      await root.locator("[data-surface=tweet-writer] textarea").waitFor({state:"attached"});
      await root.locator("[data-surface=spec-tasks] [data-task]").waitFor({state:"attached"});
      await eventually("four questions, three frames, the live-origin explanation and four file kinds",async()=>
        await root.locator(".tq-item").count()===4 && await root.locator("iframe[data-buffer=shown]").count()===3 &&
        await root.locator("[data-kind=live] [data-field=note]").count()===1 &&
        await root.locator("[data-media-live]").count()===4 && !await root.locator(".fallback").count(),15000);
    }
    await roots[0].locator("a[data-pill='BAC-1']").first().waitFor({state:"attached"});
  }

  async function compareFrames(roots,words,raw=false) {
    const docs=[];
    for(const root of roots) {
      const frames=root.locator("iframe[data-buffer=shown]");
      for(const [i,text] of words.entries()) {
        await frames.nth(i).contentFrame().getByText(text,{exact:true}).first().waitFor({state:"attached"});
        assert.equal(await frames.nth(i).getAttribute("sandbox"),raw ? "allow-scripts allow-forms allow-popups allow-popups-to-escape-sandbox" : "allow-scripts allow-forms");
        const doc=frames.nth(i).contentFrame().locator("body");
        const nested = [];
        if(raw) {
          await doc.locator(".m-diagram svg").first().waitFor({state:"attached"});
          for(const [j,label] of ["Mockup controls","Kiln page","Fenced HTML"].entries()) {
            const frame=doc.locator("iframe").nth(j);
            const inner=frame.contentFrame();
            await inner.getByText(label,{exact:true}).waitFor({state:"attached"});
            nested.push({sandbox:await frame.getAttribute("sandbox"),words:await inner.locator("body").innerText()});
          }
        }
        assert.equal(await doc.evaluate(()=>window.origin),"null");
        docs.push({nested,document:await doc.evaluate(e=>({words:e.innerText.trim(),tags:[...e.querySelectorAll("*")].map(n=>n.localName),origin:window.origin}))});
      }
    }
    assert.deepEqual(docs.slice(words.length),docs.slice(0,words.length));
  }
}

// Compare ordered semantic elements and text, descending through presentation-only divs and spans.
// Allowed differences: ticket ID enrichment; document edit controls and their explanation;
// ticket-input vs note-props availability, records and actions; explicitly boxed artifact chrome/scale.
function bodyTree(root,{boxed}) {
  const output=[];
  const normal=s=>s.replace(/\s+/g," ").trim();
  function visit(n) {
    if(n.nodeType===3) { const s=normal(n.data); if(s) output.push(s); return; }
    if(n.nodeType!==1) return;
    const tag=n.localName;
    if(n.matches("style,script, [data-pill-reason], .task-reason, [data-edit-unit], .tasks-add, .tw-tools, .tweet-writer [data-action=save], .tweet-writer [data-action=add], .tweet-writer .tw-note, .tw-state, .tq-item [role=status]")) return;
    if(boxed && n.matches("[data-artifact] > .enlarge,.pf-win [data-action=full],.pf-win [data-action=site],.pf-win [data-field=scale]")) return;
    if(n.matches("a[data-pill]")) { output.push(n.firstChild.textContent.trim()); return; }
    const attrs={};
    for(const attr of ["role","aria-label","aria-pressed","aria-checked","aria-expanded","data-kind","data-field","data-state","data-option","data-label","data-media","alt","sandbox","download","href","src"]) {
      if(!n.hasAttribute(attr)) continue;
      if(boxed && n.matches(".pan")) continue;
      let value=n.getAttribute(attr);
      if(attr==="src" && /^\/frame#f\w+$/.test(value)) value="/frame";
      attrs[attr]=value;
    }
    if("disabled" in n && !n.matches("[data-task],.tq-item :is(button,input,textarea)")) attrs.disabled=n.disabled;
    if(n.matches("input,select,textarea")) attrs.value=n.value;
    if(n.matches("input[type=checkbox]")) attrs.checked=n.checked;
    if(n.matches("img")) attrs.decoded=[n.naturalWidth,n.naturalHeight];
    if(n.matches("table,thead,th,td")) {
      attrs.display=getComputedStyle(n).display;
      attrs.header=getComputedStyle(n,"::before").content;
    }
    const semantic=!(["div","span"].includes(tag) && !Object.keys(attrs).length);
    if(semantic) output.push([tag,attrs]);
    for(const child of n.childNodes) visit(child);
    if(semantic) output.push("/"+tag);
  }
  visit(root.querySelector("[data-component=body-content] [data-ticket-body]"));
  // A pill splits one text node in three, while unenriched text stays one node.
  return output.reduce((rows,x)=>{
    if(typeof x==="string" && !x.startsWith("/") && typeof rows.at(-1)==="string" && !rows.at(-1).startsWith("/"))
      rows[rows.length-1]=(rows.at(-1)+" "+x).replace(/\s+([.,])/g,"$1");
    else rows.push(x);
    return rows;
  },[]);
}

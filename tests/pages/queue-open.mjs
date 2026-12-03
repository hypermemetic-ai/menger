// APP-121. Exercise the whole queue, including its links into the actual question.
import { call,connect } from "../../deploy/menger-call.mjs";
import { bearer,devPrincipal } from "../../scripts/throwaway-login.mjs";

export default async function ({test, assert, eventually, sy, openPage, server, session, fs, path}) {
  for (const width of [1440, 390]) {
    const epic = width === 390 ? "QPHONE" : "QDESK";
    await test("open_questions_" + width, async () => {
      const make = (...args) => sy("tickets", "create", "--epic", epic, ...args).find(e => e.ticket).ticket.id;
      const root = make("--kind", "scope", "--title", "Question tests");
      const id = make("--parent", root, "--title", "Firing schedule");
      const reader = "queue-reader-"+width, principal = devPrincipal(reader);
      sy("members","grant","--principal",principal,"--scope",epic,"--role","editor");
      const org = sy("orgs","list").find(e => e.org?.owner === principal).org.name;
      const note = sy("notes","create","--org",org,"--title","Glaze notebook","--body","Test the blue glaze").find(e => e.note).note.id;
      const ask = text => sy("tickets","inputs","ask","--ticket",id,"--question",text).find(e => e.input).input.id;
      const {context,page} = await openPage("#/queue",{signedIn:true,as:reader});
      try {
        await page.setViewportSize({width,height:844});
        const queue = page.locator("[data-surface=queue-page]");
        await queue.locator("[data-empty]").waitFor();
        assert(await queue.locator("[data-open-questions]").count() === 0,"none open");
        assert(await queue.locator("[data-field=count]").innerText()==="0" && await queue.locator("[data-empty]").innerText()==="nothing waits on you","original empty head and page");
        const start = await page.evaluate(() => performance.timeOrigin);
        // Hold reconnects while a ticket, its queue entry and a note thread change.
        const offline=make("--parent",root,"--title","Offline question");
        await context.setOffline(true);
        await page.evaluate(()=>window.__pages.sockets.forEach(s=>s.close()));
        const late=sy("tickets","inputs","ask","--ticket",offline,"--question","During sleep?").find(e=>e.input).input.id;
        sy("tickets","queue","--id",root,"--urgency","now","--reason","Queued offline");
        const missed=sy("notes","ask","--id",note,"--from","0","--to","4","--text","Offline note?","--to-whom",reader).find(e=>e.thread).thread.thread;
        await context.setOffline(false);
        await queue.locator("a[data-question]").filter({hasText:"During sleep?"}).waitFor();
        await queue.locator("a[data-question]").filter({hasText:"Offline note?"}).waitFor();
        await queue.locator('[data-id="'+root+'"]').waitFor();
        await eventually("both lists resynced without a reload",async()=>{
          const actual=await queue.locator("[data-field=count]").innerText();
          return actual==="1 queued · 2 open questions";
        });
        sy("tickets","inputs","close","--ticket",offline,"--input",late);
        sy("notes","resolve","--id",note,"--thread",missed);
        sy("tickets","unqueue","--id",root);
        await eventually("still listening after reconnect",async()=>await queue.locator("[data-field=count]").innerText()==="0");
        const first = ask("When do we fire?");
        const question = text => queue.locator("a[data-question]").filter({hasText:text});
        await question("When do we fire?").waitFor();
        assert((await question("When do we fire?").innerText()).includes("Firing schedule"),"ticket title");
        assert((await queue.locator("[data-field=count]").innerText()).includes("1 open question"),"head rises");
        const second = ask("Which kiln?");
        await question("Which kiln?").waitFor();
        assert((await queue.locator("a[data-question]").first().innerText()).includes("When do we fire?"),"oldest question first");
        assert((await question("When do we fire?").locator(".q-meta").innerText()).includes("text · now"),"kind and age");
        sy("tickets","queue","--id",id,"--urgency","now","--reason","Please decide","--input",first,"--input",second);
        await eventually("queued once with both inputs",async () => (await queue.locator("[data-field=asks]").allTextContents()).includes("2 asked") && await queue.locator("[data-question]").count() === 0);
        assert(await queue.locator("[data-field=asks]").isVisible(),"queued questions visible at this width");
        sy("tickets","unqueue","--id",id);
        await question("When do we fire?").waitFor();
        const ticket = await context.newPage();
        await ticket.goto(new URL(await question("When do we fire?").getAttribute("href"), page.url()).href);
        const target = ticket.locator('[data-input="'+first+'"]');
        await eventually("ticket opened at its question", () => target.evaluate(e => e === document.activeElement));
        await target.locator("textarea").fill("Tomorrow");
        await target.locator("[data-action='tickets.inputs.answer']").click();
        await question("When do we fire?").waitFor({state:"detached"});
        sy("tickets","inputs","close","--ticket",id,"--input",second);
        await question("Which kiln?").waitFor({state:"detached"});
        const thread = sy("notes","ask","--id",note,"--from","0","--to","4","--text","Which blue?","--to-whom",reader).find(e => e.thread).thread.thread;
        const row = question("Which blue?");
        await row.waitFor();
        assert((await row.innerText()).includes("Glaze notebook"),"note title");
        assert(await page.evaluate(() => performance.timeOrigin) === start,"same document");
        sy("tickets","queue","--id",root,"--urgency","now","--reason","Review this ticket");
        await queue.locator('[data-id="'+root+'"]').waitFor();
        for (const key of ["j","k","j","s","d","c"]) await page.keyboard.press(key);
        assert(await row.getAttribute("data-selected")==="true","j and k cross between lists");
        const queued = sy("tickets","queued","--id",root).find(e=>e.entry);
        assert(queued && !queued.entry.snoozed_until_unix,"question shortcuts preserve queued ticket");
        assert(await row.isVisible() && !await queue.locator("textarea").count(),"queue writes only on queued rows");
        await page.keyboard.press("Enter");
        const card = page.locator('article[data-thread="'+thread+'"]');
        await eventually("opens note at its question", () => card.evaluate(e => e === document.activeElement));
        await page.goBack();
        await row.waitFor();
        sy("notes","resolve","--id",note,"--thread",thread);
        await row.waitFor({state:"detached"});
        await eventually("resolved last note question hides the section",async()=>await queue.locator("[data-open-questions]").count()===0);
      } finally { await context.close(); }
    });
  }
  await test("open_questions_beyond_the_queue_page_and_a_burst",async()=>{
    const epic="QPAGE", reader="queue-page-reader";
    const root=sy("tickets","create","--epic",epic,"--kind","scope","--title","Paging").find(e=>e.ticket).ticket.id;
    sy("members","grant","--principal",devPrincipal(reader),"--scope",epic,"--role","editor");
    const ws=await connect("ws://127.0.0.1:"+server.ws,bearer(session));
    let serial=0;
    async function rpc(method,params) {
      const rows=[];
      await call(ws,++serial,method,params,item=>{if(item.type==="data")rows.push(item.content);});
      assert(!rows.some(e=>e.type==="error"),method+" fixture");
      return rows[0];
    }
    const create=async title=>(await rpc("tickets.create",{epic,parent:root,title})).ticket.id;
    try {
      for(let i=0;i<200;i++) await rpc("tickets.queue",{id:await create("Queued "+i),urgency:"now",reason:"before later rows"});
      const far=await create("Beyond the page");
      await rpc("tickets.inputs.ask",{ticket:far,question:"Queued out of view?"});
      await rpc("tickets.queue",{id:far,urgency:"whenever",reason:"beyond the window"});
      const ids=[];
      for(let i=0;i<5;i++) ids.push(await create("Burst "+i));
      const {page,context}=await openPage("#/queue",{signedIn:true,as:reader});
      try {
        const queue=page.locator("[data-surface=queue-page]");
        await queue.locator("[data-action=more]").waitFor();
        assert(!await queue.locator('[data-id="'+far+'"]').count(),"question's parent is not in the loaded page");
        const reads=()=>page.evaluate(()=>window.__pages.sent.map(s=>JSON.parse(s.d).params?.method)
          .filter(m=>["tickets.inputs.list","tickets.list","tickets.get","notes.get","notes.list"].includes(m)));
        await page.waitForTimeout(250);
        const initial=(await reads()).length;
        for(const [i,id] of ids.entries()) await rpc("tickets.inputs.ask",{ticket:id,question:"Burst question "+i});
        await eventually("the five unqueued questions appear",async()=>await queue.locator("[data-question]").count()===5);
        assert(!await queue.getByText("Queued out of view?").count(),"no duplicate from beyond the first page");
        const delta=(await reads()).slice(initial);
        assert(delta.length<=1 && !delta.some(m=>m.endsWith(".get")),"bounded burst reads: "+JSON.stringify(delta));
        console.log("five new questions on five tickets, additional reads:",JSON.stringify(delta));
        await rpc("tickets.unqueue",{id:far});
        await queue.getByText("Queued out of view?").waitFor();
      } finally {await context.close();}
    } finally {ws.close();}
  });
  await test("open_questions_keep_the_last_snapshot_until_all_pages_arrive",async()=>{
    const code="QSNAP", reader="queue-snapshot-reader";
    const root=sy("tickets","create","--epic",code,"--kind","scope","--title","Snapshot").find(e=>e.ticket).ticket.id;
    sy("members","grant","--principal",devPrincipal(reader),"--scope",code,"--role","editor");
    const file=path.join(path.dirname(session),"queue-many-inputs.md");
    fs.writeFileSync(file,Array.from({length:1001},(_,i)=>'<m-input id="item-'+i+'" kind="text"><m-question>Question '+i+'?</m-question></m-input>').join("\n\n"));
    sy("tickets","create","--epic",code,"--parent",root,"--title","Many questions","--body","@"+file);
    const {context,page}=await openPage("#/queue",{signedIn:true,as:reader});
    try {
      const rows=page.locator("[data-surface=queue-page] [data-question]");
      await eventually("the full first snapshot",async()=>await rows.count()===1001);
      await page.evaluate(()=>{
        const send=WebSocket.prototype.send, held=[];
        WebSocket.prototype.send=function(data){
          if(typeof data==="string" && data.includes('"tickets.inputs.list"')) held.push([this,data]);
          else send.call(this,data);
        };
        window.heldInputReads=held;
        window.releaseReads=()=>{WebSocket.prototype.send=send;for(const [socket,data] of held)send.call(socket,data);};
      });
      await context.setOffline(true);
      await page.evaluate(()=>window.__pages.sockets.forEach(s=>s.close()));
      sy("tickets","inputs","ask","--ticket",root,"--question","During the long snapshot?");
      await context.setOffline(false);
      await eventually("a replacement read is held",()=>page.evaluate(()=>heldInputReads.length>0));
      assert(await rows.count()===1001,"the previous complete list stays on screen while the new read is held");
      await page.evaluate(()=>releaseReads());
      await eventually("the second page and offline change both arrive",async()=>await rows.count()===1002);
      assert(await rows.filter({hasText:"During the long snapshot?"}).count()===1,"new question from the replacement snapshot");
    } finally {await context.close();}
  });
  await test("open_questions_use_principal_for_a_reader_without_a_name",async()=>{
    const reader="unnamed-reader", principal=devPrincipal(reader);
    sy("members","grant","--principal",principal,"--scope","QPAGE","--role","viewer");
    const org=sy("orgs","list").find(e=>e.org?.owner===principal).org.name;
    const id=sy("notes","create","--org",org,"--title","Name fallback","--body","Who reads this?").find(e=>e.note).note.id;
    sy("notes","ask","--id",id,"--from","0","--to","3","--text","Principal question?","--to-whom",principal);
    sy("notes","ask","--id",id,"--from","0","--to","3","--text","Someone else's question?","--to-whom","elsewhere");
    const {page,context}=await openPage("#/queue",{signedIn:true,as:reader});
    try {
      // The fixture provider always sets a name. Exercise the optional wire
      // field with the same authenticated browser and its actual principal.
      await context.addInitScript(()=>{
        const get=Object.getOwnPropertyDescriptor(MessageEvent.prototype,"data").get;
        Object.defineProperty(MessageEvent.prototype,"data",{get(){
          const v=get.call(this);
          if(typeof v!=="string" || !v.includes('"type":"me"')) return v;
          const msg=JSON.parse(v),row=msg.params?.result?.content;
          if(row?.type!=="me") return v;
          delete row.name;window.sawNameless=true;return JSON.stringify(msg);
        }});
      });
      await page.reload();
      await page.locator("[data-question]").filter({hasText:"Principal question?"}).waitFor();
      assert(await page.evaluate(()=>window.sawNameless),"name removed in members.mine");
      assert(!await page.getByText("Someone else's question?").count(),"only questions for this principal");
    } finally {await context.close();}
  });
}

// The directory reads the same thread opened on its source page.
export default async ({ test, assert, eventually, sy, openPage }) => {
  const make = (text) => sy("threads","create","--anchor.route","#/board?directory=check","--anchor.path","body",
    "--anchor.fx","0.2","--anchor.fy","0.2","--text",text).find(e=>e.thread).thread;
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
      const target="#/board?directory=check&discussion="+first.id;
      assert(await row(first.id).locator("a").getAttribute("href")===target,"source route and same thread id preserved");
      await row(first.id).locator("a").click();
      await page.waitForURL(url=>url.hash===target);
      await page.getByRole("dialog",{name:"Comment thread"}).getByText(first.text,{exact:true}).waitFor();
      await page.goBack();
      await row(first.id).waitFor();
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
      assert((await nativeRow.getAttribute("href")).endsWith("?thread="+native),"native thread uses its original range anchor");
      patch({[key]:{x:50,y:90,text:"Canvas thread directory fixture",by:"builder",at:Date.now()}});
      const row=directory.getByRole("link",{name:/Canvas thread directory fixture/});
      await row.waitFor();
      const href="#/note/"+note+"?comment="+pin;
      assert((await row.getAttribute("href"))===href,"same canvas pin");
      await directory.getByRole("searchbox").fill("Threads canvas fixture");
      await row.waitFor();
      await row.click();
      await page.waitForURL(url=>url.hash===href);
      const chat=page.locator("[data-comment-chat='"+pin+"']");
      await chat.getByText("Canvas thread directory fixture",{exact:true}).waitFor();
      await page.goBack();
      await row.waitFor();
      patch({["menger.resolved."+pin]:{at:Date.now(),by:"builder"}});
      await row.waitFor({state:"detached"});
    } finally {
      sy("notes","delete","--id",note);
      await context.close();
    }
  });
};

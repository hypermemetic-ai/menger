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
};

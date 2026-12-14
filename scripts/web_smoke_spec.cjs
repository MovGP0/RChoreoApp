// Run against the packaged site, including the project path prefix used by Pages.
const assert = require("node:assert/strict");
const { chromium } = require("playwright-core");

async function checkSite(url) {
  const browser = await chromium.launch({
    channel: process.env.BROWSER_CHANNEL || "chrome",
    args: ["--enable-unsafe-swiftshader"],
  });
  const errors = [];
  try {
    const page = await browser.newPage();
    page.on("pageerror", error => errors.push(error.message));
    page.on("console", message => {
      if (message.type() === "error") errors.push(message.text());
    });
    page.on("response", response => {
      if (!response.ok() && response.status() >= 400) errors.push(response.url());
    });
    await page.goto(url);
    for (const width of [360, 1280]) {
      await page.setViewportSize({ width, height: 800 });
      assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    }
    const links = await page.locator("a[download]").evaluateAll(nodes => nodes.map(n => n.href));
    assert.equal(links.length, 4);
    for (const link of links) assert((await page.request.head(link)).ok(), link);

    await page.getByRole("link", { name: "Launch web app" }).click();
    await page.waitForURL(new URL("app/", url).href);
    await page.waitForFunction(() => {
      const canvas = document.querySelector("canvas");
      return canvas && canvas.width >= 1000 && canvas.height >= 600;
    }, null, { timeout: 30000 });
    await page.evaluate(() => new Promise(resolve =>
      requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
    if (errors.length) console.error(errors.join("\n"));
  }
}

checkSite(process.argv[2]).catch(error => {
  console.error(error);
  process.exitCode = 1;
});

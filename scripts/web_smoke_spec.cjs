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
    for (const width of [360, 768, 1024, 1280]) {
      await page.setViewportSize({ width, height: 800 });
      assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    }
    const packages = {
      "Windows x64": "ChoreoApp-windows-x64.exe",
      "Windows ARM64": "ChoreoApp-windows-arm64.exe",
      "Linux x64": "rchoreo_desktop-linux-x64.zip",
      "Linux ARM64": "rchoreo_desktop-linux-arm64.zip",
      "macOS Intel": "rchoreo_desktop-macos-x64.zip",
      "macOS Apple silicon": "rchoreo_desktop-macos-arm64.zip",
      "Android": "ChoreoApp-android.apk",
    };
    const links = await page.locator("a[download]").evaluateAll(nodes =>
      nodes.map(n => [n.innerText.split("\n")[0], n.href]));
    const expected = { ...packages, "Checksums": "SHA256SUMS" };
    assert.equal(links.length, Object.keys(expected).length);
    const sums = await page.request.get(new URL("downloads/SHA256SUMS", url).href);
    assert(sums.ok());
    const files = (await sums.text()).trim().split("\n").map(line => line.split("  ")[1]);
    assert.deepEqual(files.sort(), Object.values(packages).sort());
    for (const [label, name] of Object.entries(expected)) {
      const link = links.find(([title]) => title === label)?.[1];
      assert.equal(link, new URL("downloads/" + name, url).href, label);
      assert((await page.request.head(link)).ok(), link);
    }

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

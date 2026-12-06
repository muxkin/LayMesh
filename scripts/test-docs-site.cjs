// Published routes and interactions that connect the manual, gallery and live editor.
const assert = require('node:assert/strict');
const {chromium} = require(process.env.PLAYWRIGHT_MODULE || 'playwright');
const base = process.argv[2];
if (!base) throw Error('Usage: node scripts/test-docs-site.cjs SITE_URL');

async function compiled(page, workspace, previous = 0) {
  await workspace.scrollIntoViewIfNeeded();
  await page.waitForFunction(({entry, previous}) => {
    const module = document.querySelector(`.example-module[data-entry="${entry}"]`);
    if (module.dataset.liveState === 'error') throw Error(module.querySelector('.live-diagnostics').textContent);
    return module.dataset.liveState === 'success' && Number(module.dataset.generation) > previous;
  }, {entry: await workspace.getAttribute('data-entry'), previous}, {timeout: 90000});
}

(async () => {
  const browser = await chromium.launch({executablePath: process.env.CHROMIUM_PATH, args:['--no-sandbox','--no-proxy-server']});
  try {
    const page = await browser.newPage({viewport:{width:1440, height:1000}});
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    const go = path => page.goto(new URL(path, base).href);
    await go('docs/topics/anchors.zh-CN.html');
    const toc = page.locator('.toc-toggle');
    if (await toc.getAttribute('aria-expanded') === 'true') await toc.click();
    const workspace = page.locator('.example-module').first();
    await compiled(page, workspace);
    const editor = workspace.locator('.source-panel:not([hidden]) .cm-content');
    const original = await editor.innerText();
    const previous = Number(await workspace.getAttribute('data-generation'));
    const changed = original.replace('fraction=0.5', 'fraction=0.75');
    assert.notEqual(changed, original);
    await editor.fill(changed);
    await editor.press('Control+Enter');
    await compiled(page, workspace, previous);
    const edited = Number(await workspace.getAttribute('data-generation'));
    await workspace.locator('.live-reset').click();
    await compiled(page, workspace, edited);
    assert.equal(await editor.innerText(), original);

    await go('docs/topics/recipe-python-data.zh-CN.html');
    const project = page.locator('.example-module').first();
    await compiled(page, project);
    const python = project.getByRole('tab', {name:/\.py$/});
    await python.click();
    const panel = project.locator('.source-panel:not([hidden])');
    assert.equal(await panel.locator('[contenteditable="true"]').count(), 0);
    assert.ok((await panel.locator('.code-raw').inputValue()).includes('save_source'));
    await project.getByRole('tab', {name:/\.lay$/}).first().click();
    assert.equal(await project.locator('.source-panel:not([hidden]) [contenteditable="true"]').count(), 1);

    await go('docs/topics/transforms.zh-CN.html#transforms');
    await page.waitForURL('**/docs/topics/anchors.zh-CN.html#transforms');
    assert.equal(await page.locator('#transforms').count(), 1);
    await page.locator('.lang-switch').click();
    await page.waitForURL('**/en/docs/topics/anchors.html#transforms');
    assert.equal(await page.locator('#transforms').count(), 1);
    await go('en/docs/topics/editors.html#lsp-integration-in-other-ides');
    assert.equal(await page.locator('#lsp-integration-in-other-ides').count(), 1);

    await go('docs/gallery/index.html');
    const cards = page.locator('.gallery-grid .example-card');
    const total = await cards.count();
    await page.locator('[data-filter="plots"]').click();
    const visible = page.locator('.gallery-grid .example-card:visible');
    assert.ok(await visible.count() > 0 && await visible.count() < total);
    assert.ok(await visible.evaluateAll(nodes => nodes.every(el => el.dataset.category === 'plots')));
    await page.keyboard.press('Control+k');
    await page.locator('.search-dialog input').fill('plot_area');
    await page.locator('.search-result[href$="/docs/topics/plot-area.zh-CN.html"]').waitFor({state: 'visible'});
    await page.keyboard.press('Escape');

    await go('en/docs/topics/interface-reference.html');
    await page.locator('#api-filter').fill('plot.bar');
    assert.ok(await page.locator('.api-entry:visible').count() > 0);
    assert.ok(await page.locator('.api-entry[hidden]').count() > 0);
    assert.deepEqual(errors, []);
    console.log('Passed workspace edit/restore, multi-file tabs, redirects, language switch, gallery, search and API filter.');
  } finally {
    await browser.close();
  }
})().catch(error => {console.error(error); process.exitCode = 1;});

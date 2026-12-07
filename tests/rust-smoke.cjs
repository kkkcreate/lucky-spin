const { chromium } = require('playwright');
const { spawn } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const net = require('node:net');
const assert = require('node:assert/strict');
const defaults = () => structuredClone(require('../src-tauri/defaults.json'));
const delay = ms => new Promise(resolve => setTimeout(resolve, ms));
async function open(exe, profile) {
  const server = net.createServer(); await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const port = server.address().port; await new Promise(resolve => server.close(resolve));
  const child = spawn(exe, [], { windowsHide: true, env: { ...process.env, APPDATA: profile, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}` }, stdio: 'ignore' });
  let browser;
  try {
    for (let i = 0; i < 120; i++) {
      if (child.exitCode !== null) throw Error('Rust 程序提前退出：' + child.exitCode);
      try { const response = await fetch(`http://127.0.0.1:${port}/json/version`); if (response.ok) break; } catch {}
      await delay(250);
    }
    browser = await chromium.connectOverCDP(`http://127.0.0.1:${port}`);
    let page;
    for (let i = 0; i < 80; i++) { page = browser.contexts()[0]?.pages()[0]; if (page) break; await delay(100); }
    if (!page) throw Error('未找到 Rust 应用窗口');
    await page.waitForSelector('.prize-row', {state:'attached'});
    return { page, close: async () => { await browser.close(); child.kill(); await delay(600); } };
  } catch (error) { if (browser) await browser.close(); child.kill(); throw error; }
}
(async () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'rust-usb-test-'));
  const first = path.join(root, 'U盘A'), second = path.join(root, 'U盘B');
  for (const folder of [first, second]) fs.mkdirSync(path.join(folder, 'data'), { recursive: true });
  const version = require('../src-tauri/tauri.conf.json').version;
  const original = path.resolve(`dist/LuckySpin-Rust-${version}-Windows.exe`);
  const exe = path.join(first, '抽奖.exe'); fs.copyFileSync(original, exe);
  fs.writeFileSync(path.join(first, 'data/lottery.json'), JSON.stringify(defaults()));
  let session = await open(exe, path.join(root, '电脑A配置')); let expected;
  try {
    let page = session.page;
    assert.equal(await page.locator('#pool-panel').isVisible(), false);
    assert.equal(await page.locator('#pool-toggle').getAttribute('aria-checked'), 'false');
    await page.locator('#pool-toggle').click();
    assert.equal(await page.locator('#pool-panel').isVisible(), true);
    await page.locator('#pool-toggle').click();
    assert.equal(await page.locator('#pool-panel').isVisible(), false);
    assert.equal(await page.locator('#skip').count(), 0);
    assert.equal(await page.locator('svg.hero-crystal').count(), 1);
    await page.locator('#draw-five').click(); await page.locator('#result-confirm').click();
    assert.equal((await page.evaluate(() => window.lottery.state())).history.length, 5);
    await page.locator('#history-open').click();
    await page.locator('[data-record]').first().click(); await page.locator('#delete-confirm').click();
    await page.waitForFunction(() => document.querySelectorAll('.history-item').length === 4);
    await page.locator('[data-close="history-dialog"]').click();
    await page.locator('#admin-open').click();
    const config = defaults(); config.title = 'Rust U盘奖池';
    const fixture = path.join(root, 'pool.json'); fs.writeFileSync(fixture, JSON.stringify(config));
    await page.locator('#pool-file').setInputFiles(fixture);
    await page.waitForFunction(() => document.querySelector('#activity-title').value === 'Rust U盘奖池');
    await page.locator('button[type="submit"]').click();
    expected = await page.evaluate(() => window.lottery.state());
    assert.equal(expected.history.length, 4); assert.equal(expected.totalDraws, 5);
    assert.deepEqual(JSON.parse(fs.readFileSync(path.join(first, 'data/lottery.json'))), expected);
    await page.screenshot({ path: 'test-results/rust-main.png' });
  } finally { await session.close(); }
  fs.copyFileSync(original, path.join(second, '改名后的抽奖.exe'));
  fs.copyFileSync(path.join(first, 'data/lottery.json'), path.join(second, 'data/lottery.json'));
  session = await open(path.join(second, '改名后的抽奖.exe'), path.join(root, '电脑B配置'));
  try {
    let page = session.page;
    expected.sessionDraws = 0;
    expected.prizes.forEach(p => p.stock = p.resetStock);
    assert.deepEqual(await page.evaluate(() => window.lottery.state()), expected);
    assert.equal(await page.locator('#draw-total').textContent(), '0');
    await page.locator('#admin-open').click();
    const scheduled = defaults(); scheduled.prizes = scheduled.prizes.slice(0,2);
    Object.assign(scheduled.prizes[0], {stock:2, resetStock:2, weight:0, scheduledDraws:[2,5]});
    Object.assign(scheduled.prizes[1], {stock:-1, resetStock:-1, scheduledDraws:[]});
    const ruleFile = path.join(root, 'scheduled.json'); fs.writeFileSync(ruleFile, JSON.stringify(scheduled));
    await page.locator('#pool-file').setInputFiles(ruleFile);
    await page.waitForFunction(() => document.querySelectorAll('.admin-row').length === 2);
    assert.equal(await page.locator('[data-field="scheduledDraws"]').first().inputValue(), '2,5');
    const picture = await page.evaluate(() => { const c=document.createElement('canvas'); c.width=700;c.height=300;c.getContext('2d').fillRect(0,0,700,300);return c.toDataURL('image/png').split(',')[1]; });
    await page.locator('[data-image]').first().setInputFiles({name:'prize.png',mimeType:'image/png',buffer:Buffer.from(picture,'base64')});
    await page.locator('.image-upload img').first().waitFor();
    await page.locator('button[type="submit"]').click();
    assert.ok((await page.evaluate(() => window.lottery.state())).prizes[0].image.startsWith('data:image/png;base64,'));
    await page.locator('#draw-five').click(); await page.locator('#result-confirm').click();
    let current = await page.evaluate(() => window.lottery.state());
    assert.deepEqual(current.history.slice(0,5).map(p=>p.id), ['p2','p1','p2','p2','p1']);
    assert.equal(current.sessionDraws,5); assert.equal(current.prizes[0].stock,0);
    await page.locator('#admin-open').click(); await page.locator('#reset-open').click(); await page.locator('#reset-confirm').click();
    await page.waitForFunction(() => !document.querySelector('#reset-dialog').open);
    current = await page.evaluate(() => window.lottery.state());
    assert.equal(current.sessionDraws,0); assert.equal(current.prizes[0].stock,2); assert.equal(current.history.length,9);
    await page.screenshot({path:'test-results/modern-admin.png'});
    await page.locator('[data-close="admin-dialog"]').click();
    await page.locator('#draw-five').click(); await page.locator('#result-confirm').click();
    await session.close();
    session = await open(path.join(second, '改名后的抽奖.exe'), path.join(root, '电脑B配置')); page = session.page;
    current = await page.evaluate(() => window.lottery.state());
    assert.equal(current.sessionDraws,0); assert.equal(current.prizes[0].stock,2); assert.equal(current.history.length,14);
    assert.equal(await page.locator('#draw-total').textContent(),'0');
    assert.equal(await page.locator('.prize-row img').count(),1);
    await page.locator('#history-open').click(); await page.locator('#clear-history').click(); await page.locator('#delete-confirm').click();
    await page.waitForFunction(() => document.querySelector('#clear-history').disabled);
    await page.locator('[data-close="history-dialog"]').click();
    await page.locator('#admin-open').click();
    while (await page.locator('[data-delete]').count()) await page.locator('[data-delete]').first().click();
    await page.locator('button[type="submit"]').click();
    await page.locator('#draw-one').click(); await page.locator('#pool-alert').waitFor({ state: 'visible' });
    assert.match(await page.locator('#pool-alert-text').textContent(), /奖池为空/);
    assert.equal(JSON.parse(fs.readFileSync(path.join(second, 'data/lottery.json'))).history.length, 0);
    assert.equal(JSON.parse(fs.readFileSync(path.join(first, 'data/lottery.json'))).history.length, 4);
    console.log('PASS 现代版：真实 WebView2 五连抽、指定次数、图片上传展示、重置、重启库存恢复和计数归零、删除清空、导入、空奖池提示、便携目录移动');
  } finally { await session.close(); }
})().catch(e => { console.error(e); process.exitCode = 1; });

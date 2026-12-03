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
    await page.waitForSelector('.prize-row');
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
    const page = session.page;
    await page.locator('#skip').check();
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
    const page = session.page;
    assert.deepEqual(await page.evaluate(() => window.lottery.state()), expected);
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
    console.log('PASS Rust EXE：真实 WebView2 窗口抽奖、删除/清空、导入、空奖池提示、磁盘保存；移动并重命名 EXE、切换用户目录后完整保留数据');
  } finally { await session.close(); }
})().catch(e => { console.error(e); process.exitCode = 1; });

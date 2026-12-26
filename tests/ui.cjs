/* Run against the read-only diagnostics snapshot. IPC is stubbed so no test
   can change display settings, launch programs, or register shortcuts. */
const fs = require('node:fs');
const path = require('node:path');
const assert = require('node:assert/strict');
const { chromium } = require('../.build/node_modules/playwright-core');
const root = path.join(__dirname, '..');
const read = (file) => fs.readFileSync(path.join(root, file), 'utf8');
const out = (name) => path.join(root, '.build', name);
const html = read('ui/index.html')
  .replace('/*STYLES*/', () => read('ui/style.css'))
  .replace('/*SCRIPT*/', () => read('ui/app.js'))
  .replace('PINKPEEK_TRANSLATIONS', () => read('ui/strings.json'))
  .replace('font-src data:; img-src data:', "font-src 'self' data: file:; img-src 'self' data: file:");
const data = JSON.parse(read('target/debug/data/diagnostics.json'));
fs.writeFileSync(out('preview.html'), html);
(async () => {
  const browser = await chromium.launch({ channel: 'msedge', headless: true });
  try {
    const page = await browser.newPage({ viewport: { width: 552, height: 562 } });
    const errors = [];
    page.on('pageerror', (err) => {
      errors.push(err.message);
      console.error(err.message);
    });
    page.on('console', (msg) => {
      if (msg.type() === 'error') console.log(msg.text());
    });
    await page.addInitScript((snapshot) => {
      window.calls = [];
      window.ipc = {
        postMessage: (s) => {
          const cmd = JSON.parse(s);
          window.calls.push(cmd);
          if (cmd.op === 'preferences') snapshot.config = cmd.config;
          if (cmd.op === 'start') {
            snapshot.running = true;
            snapshot.profile = cmd.profile;
          }
          if (cmd.op === 'stop') snapshot.running = false;
          if (cmd.op === 'favorite') {
            const arr = snapshot.config.favorites;
            const i = arr.findIndex((v) => String(v) === String(cmd.size));
            if (i >= 0) arr.splice(i, 1);
            else arr.push(cmd.size);
          }
          if (cmd.op === 'save') snapshot.config.custom.push(cmd.size);
          if (cmd.op === 'delete')
            snapshot.config.custom = snapshot.config.custom.filter((s) => String(s) !== String(cmd.size));
          setTimeout(() => window.receive({ state: structuredClone(snapshot), op: cmd.op }), 30);
        },
      };
    }, data);
    await page.goto(require('node:url').pathToFileURL(out('preview.html')).href);
    const click = async (selector) => {
      await page.locator(selector).first().click({ timeout: 2000 });
      await page.waitForTimeout(100);
    };
    const snap = async (name) => {
      await page.waitForTimeout(755);
      await page.screenshot({ path: out(name + '.png') });
      console.log(
        name,
        await page.evaluate(() => [
          document.querySelector('main').scrollHeight,
          document.querySelector('main').clientHeight,
        ]),
      );
    };

    const act = (op) => click('[data-do="' + op + '"]');
    const key = (name) => click('[data-key="' + name + '"]');
    const tab = (i) => click('#nav [data-index="' + i + '"]');
    const wait = (n) => page.waitForTimeout(n);
    const layoutErrors = [];
    const checkLayout = async (name, save = false) => {
      if (save) await snap(name);
      else await wait(100);
      const issues = await page.evaluate(() => {
        const problems = [];
        if (document.querySelector('main').scrollHeight > document.querySelector('main').clientHeight + 1)
          problems.push('main scroll');
        for (const el of document.querySelectorAll(
          'header,nav,footer,.row,.fold-head,.bar,.hero,.deck,.pick,.btn, .quick, .meta, .status, .card, #language button, .dialog-actions',
        )) {
          if (
            !el.getClientRects().length ||
            el.closest('[inert]') ||
            getComputedStyle(el).visibility === 'hidden'
          )
            continue;
          if (el.scrollWidth > el.clientWidth + 3)
            problems.push(
              el.nodeName + ' ' + el.className + ' overflow ' + el.scrollWidth + ' ' + el.clientWidth,
            );
          const rect = el.getBoundingClientRect();
          if (rect.left < -2 || rect.right > innerWidth + 2) problems.push(el.className + ' outside');
        }
        if (/[·・—–]/.test(document.body.innerText)) problems.push('forbidden punctuation');
        return problems;
      });
      if (issues.length) console.log(name, issues);
      if (issues.length) layoutErrors.push([name, issues]);
    };
    await page.waitForSelector('.buddy', { timeout: 3500 });
    await checkLayout('home', true);
    await page.hover('.buddy .pet');
    assert.equal(await page.locator('.buddy').evaluate((b) => b.classList.contains('hop')), true);
    for (const id of ['min', 'close']) {
      const button = page.locator('[data-do=' + id + ']');
      await button.hover();
      await page.waitForTimeout(100);
      assert.ok(await button.evaluate((b) => b.getAnimations({ subtree: true }).length > 0));
      await button.click();
      await page.waitForTimeout(190);
      assert.ok(await page.evaluate((op) => window.calls.some((cmd) => cmd.op === op), id));
    }
    await click('[data-do=quick]');
    assert.equal(await page.locator('[data-do=quick]').getAttribute('aria-checked'), 'true');
    await click('[data-do=quick]');

    const first = await page.locator('.ticket button:first-child .value').innerText();
    await act('stepForward');
    assert.notEqual(await page.locator('.ticket button:first-child .value').innerText(), first);
    await page.keyboard.press('ArrowLeft');
    assert.equal(await page.locator('.ticket button:first-child .value').innerText(), first);
    await act('favorite');
    assert.equal(await page.locator('.ticket .tool').getAttribute('aria-pressed'), 'true');
    await act('favorite');
    await act('browse');
    await checkLayout('library', true);
    await act('next');
    await act('prev');
    await click('.pick[data-size="1440x1080"]');
    await act('apply');
    assert.deepEqual(await page.evaluate(() => window.calls.at(-1)), { op: 'apply', size: [1440, 1080] });
    await act('search');
    await page.fill('#query', '1440x1080');
    assert.equal(await page.locator('.card').count(), 1);
    await page.keyboard.press('Escape');
    await act('view');
    assert.equal(await page.locator('.rows').count(), 1);
    await act('custom');
    await snap('custom');
    await page.fill('#width', '1680');
    await page.fill('#height', '1050');
    await act('save');
    await act('delete');
    await act('back');
    await tab(1);
    await checkLayout('hotkey', true);
    await key('pair');
    await checkLayout('pair', true);
    await page.locator('#stretch').click();
    await page.keyboard.press('Escape');
    await act('start');
    assert.equal(await page.isDisabled('#stretch'), true);
    await act('stop');
    await key('focus');
    await checkLayout('focus', true);
    await key('refocus');
    assert.equal(await page.isDisabled('#delay'), true);
    await key('refocus');
    await tab(2);
    await checkLayout('monitors', true);
    await key('devices');
    await checkLayout('devices', true);
    if (await page.locator('[data-do=disableAll]').count()) {
      await act('disableAll');
      await snap('confirm');
      await act('dismiss');
    }
    await tab(3);
    await checkLayout('settings', true);
    await key('look');
    await key('dark');
    await checkLayout('dark', true);
    await key('dark');
    await wait(450);
    await key('motion');
    await checkLayout('motion', true);
    await key('fast');
    await key('off');
    assert.equal(await page.locator('html').getAttribute('data-motion'), 'off');
    for (const lang of ['hu', 'ja', 'ru', 'en']) {
      if (!(await page.locator('[data-fold="language"].open').count())) await key('language');
      await key(lang);
      assert.equal(await page.locator('html').getAttribute('lang'), lang);
      await checkLayout('language-' + lang, true);
      await key('launch');
      await checkLayout('launch-' + lang, lang === 'hu');
      await key('look');
      await checkLayout('look-' + lang);
      await key('motion');
      await checkLayout('motion-' + lang);
      await act('help');
      await click('summary');
      await checkLayout('faq-' + lang, lang === 'ja');
      await act('dismiss');
      await tab(0);
      await checkLayout('home-' + lang, lang !== 'en');
      await act('browse');
      await checkLayout('library-' + lang);
      await act('custom');
      await checkLayout('custom-' + lang);
      await act('dismiss');
      await tab(1);
      if (!(await page.locator('[data-fold="focus"].open').count())) await key('focus');
      await checkLayout('focus-' + lang);
      await key('pair');
      await checkLayout('pair-' + lang);
      await tab(2);
      await checkLayout('devices-' + lang);
      await tab(3);
    }
    await key('smooth');
    await tab(0);
    await page.setViewportSize({ width: 424, height: 504 });
    await checkLayout('compact', true);
    assert.deepEqual(errors, []);
    assert.deepEqual(layoutErrors, []);
    console.log('UI OK');
  } finally {
    await browser.close();
  }
})().catch((err) => {
  console.error(err);
  process.exitCode = 1;
});

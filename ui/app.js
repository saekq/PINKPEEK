(() => {
  'use strict';
  const $ = (s) => document.querySelector(s),
    $$ = (s) => [...document.querySelectorAll(s)];
  const root = document.documentElement;
  const copy = PINKPEEK_TRANSLATIONS;
  const paths = {
    palette:
      'M12 3a9 9 0 1 0 0 18h1a2 2 0 0 0 1-3.8 2 2 0 0 1 1-3.7h3C24 13.5 21 3 12 3ZM7 11h.2M10 7.5h.2M15 8.5h.2',
    globe: 'M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M3 12h18M12 3q-8 9 0 18 8-9 0-18Z',
    rocket: 'M9 15 6 12Q11 2 21 3q1 10-9 15Zm-3-3H2q1-5 7-5m3 11v4q5-1 5-7M4 17l-2 5 5-2M16 8h.1',
    sparkle: 'M10 3Q9 12 2 13q7 1 8 9 1-8 8-9-7-1-8-10Zm9-1v6m-3-3h6',
    menu: 'M4 6h16M4 12h16M4 18h16',
    screen: 'M4 4h16q2 0 2 2v10q0 2-2 2H4q-2 0-2-2V6q0-2 2-2M9 21h6m-3-3v3',
    keyboard:
      'M4 5h16q2 0 2 2v10q0 2-2 2H4q-2 0-2-2V7q0-2 2-2M6 9h.1M10 9h.1M14 9h.1M18 9h.1M6 12h.1M10 12h.1M14 12h.1M18 12h.1M9 15h6',
    monitors: 'M2 5h13v10H2zM6 18h5M8.5 15v3M18.5 8H22v10H14M17 18v3M14 21h6',
    settings:
      'M3 7h3m5 0h10M3 17h10m5 0h3M11 7a2.5 2.5 0 1 1-5 0 2.5 2.5 0 1 1 5 0M18 17a2.5 2.5 0 1 1-5 0 2.5 2.5 0 1 1 5 0',
    help: 'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M9 9a3 3 0 1 1 5 2.2Q12 12 12 14m0 3h.01',
    close: 'M6 6l12 12M6 18 18 6',
    minus: 'M5 12h14',
    plus: 'M4 12h16M12 4v16',
    moon: 'M21 13A9 9 0 0 1 11 3a9 9 0 1 0 10 10Z',
    sun: 'M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0M12 1v2m0 18v2M1 12h2m18 0h2M4 4l1.5 1.5m13 13L20 20M4 20l1.5-1.5m13-13L20 4',
    search: 'M18 10.5a7.5 7.5 0 1 1-15 0 7.5 7.5 0 1 1 15 0m-2 5.5 5 5',
    grid: 'M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z',
    list: 'M4 5h.2M9 5h11M4 12h.2M9 12h11M4 19h.2M9 19h11',
    right: 'm9 6 6 6-6 6',
    left: 'm15 6-6 6 6 6',
    down: 'm6 9 6 6 6-6',
    arrow: 'M3 12h17m-7-7 7 7-7 7',
    restore: 'M4 4v6h6M4 10a8.3 8.3 0 1 1 1 7',
    check: 'm4 12 5 5L20 6',
    swap: 'M3 8h17l-4-4M21 16H4l4 4',
    heart: 'M12 21 3.8 13C-2 6 6-1 12 6c6-7 14 0 8.2 7Z',
    fit: 'M8 3H3v5m13-5h5v5M3 16v5h5m8 0h5v-5M7 12h10M9 10l-2 2 2 2m6-4 2 2-2 2',
    bolt: 'm14 2-11 12h8l-1 8 11-13h-8Z',
    pause: 'M8 6v12M16 6v12',
    play: 'M6 4v16l13-8Z',
    out: 'M13 4h7v7M20 4 9 15M9 5H4v15h15v-5',
    shield: 'M12 2 3 6v5q1 7 9 11 8-4 9-11V6Z M12 8v5m0 3h.01',
    pulse: 'M2 12h4l3-8 5 16 3-8h5',
    trash: 'M3 6h18M9 6V3h6v3M5 6l1 15h12l1-15M10 10v7m4-7v7',
  };
  function icon(name, n = 19) {
    return `<svg aria-hidden="true" class="i i-${name}" width="${n}" height="${n}" viewBox="0 0 24 24"><path d="${paths[name]}"/></svg>`;
  }
  const esc = (s) =>
    String(s).replace(
      /[&<>"']/g,
      (x) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[x],
    );
  const attr = (s) => `aria-label="${esc(s)}" title="${esc(s)}"`;
  const tool = (op, ic, label, extra = '') =>
    `<button class="tool" data-do="${op}" ${attr(label)} ${extra}>${icon(ic)}</button>`;
  const btn = (op, html, cls = '', extra = '') =>
    `<button class="btn ${cls}" data-do="${op}" ${extra}>${html}</button>`;
  const eq = (a, b) => a?.join('x') === b?.join('x'),
    fmt = (size) => size.join(' × '),
    parse = (s) => s.split('x').map(Number);
  const gcd = (a, b) => (b ? gcd(b, a % b) : a);
  const ratio = ([w, h]) => {
    const d = gcd(w, h);
    return `${w / d}:${h / d}`;
  };
  const uniq = (arr) => [...new Set(arr.map((a) => a.join('x')))].map(parse);
  const has = (arr, res) => arr.some((x) => eq(x, res));
  let state,
    screenInfo,
    cfg,
    draft,
    selected,
    tab = 0,
    page = 0,
    search = '',
    list = false,
    filterFav = false,
    busy = false;
  let toastTimer,
    guardTimer,
    dialogKind = '',
    pendingSize,
    disableIds = [];

  const langNames = { en: 'English', hu: 'Magyar', ja: '日本語', ru: 'Русский' };
  const t = (key) => copy[key][Math.max(0, Object.keys(langNames).indexOf(cfg?.language))];
  const locked = () => (state.running ? 'disabled' : '');
  const support = (size) => screenInfo.modes.find((x) => eq(x.size, size));
  const rate = (m) => (!m ? t('unavailable') : m.hz > 1 ? m.hz + ' Hz' : t('autoRate'));
  const tabs = ['home', 'hotkey', 'monitors', 'settings'];
  const symbols = ['screen', 'keyboard', 'monitors', 'settings'];
  const foldState = new Map();
  let browsing = false,
    direction = 1;
  const sizes = (size) => `${size[0]}<span class="times">×</span>${size[1]}`;
  const titleWord = (id) => langNames[id] || langNames.en;
  const bounce = (element, frames, ms = 380, delay = 0, easing = 'cubic-bezier(.27,.75,.32,1)') => {
    if (!element || cfg.motion === 'off') return;
    const speed = cfg.motion === 'fast' ? 0.52 : 1;
    return element.animate(frames, { duration: ms * speed, delay: delay * speed, easing, fill: 'backwards' });
  };
  function assemble(container, dir = 1) {
    const blocks = [...container.querySelectorAll('[data-pop]')];
    blocks.forEach((elem, n) => {
      const angle = (n % 2 === 0 ? -1 : 1) * dir;
      bounce(
        elem,
        [
          { opacity: 0, transform: `translate(${dir * 13}px,18px) scale(.83,.69) rotate(${angle * 1.6}deg)` },
          { opacity: 1, transform: 'translate(0,-3px) scale(1.015,1.055)', offset: 0.52 },
          { transform: 'translate(0,1px) scale(1,.984)', offset: 0.78 },
          { transform: 'none' },
        ],
        418,
        Math.min(n, 6) * 47,
      );
    });
  }
  function request(op, body = {}) {
    if (!['drag', 'close', 'min', 'smoke'].includes(op)) {
      if (busy) return;
      busy = true;
      root.dataset.busy = op;
    }
    window.ipc.postMessage(JSON.stringify({ op, ...body }));
  }
  function toast(msg, bad = false) {
    const el = $('#toast');
    clearTimeout(toastTimer);
    el.textContent = msg;
    el.className = bad ? 'show error' : 'show';
    toastTimer = setTimeout(() => (el.className = ''), bad ? 5200 : 2200);
  }
  function preferences(patch) {
    if (busy) return;
    const update = () => {
      Object.assign(cfg, patch);
      applyTheme();
      request('preferences', { config: cfg });
    };
    if ('dark' in patch && cfg.motion !== 'off' && document.startViewTransition) {
      root.classList.add('theme-wipe');
      document.startViewTransition(update).finished.finally(() => root.classList.remove('theme-wipe'));
    } else update();
  }
  function applyTheme() {
    root.lang = cfg.language;
    root.classList.toggle('dark', cfg.dark);
    root.dataset.motion = cfg.motion;
    root.dataset.effects = cfg.effects ? 'on' : 'off';
  }
  function burst(button) {
    if (!cfg.effects || cfg.motion === 'off') return;
    const r = button.getBoundingClientRect();
    for (let i = 0; i < 9; i++) {
      const p = document.createElement('i'),
        a = i * 2.4;
      const d = i % 2 ? 25 : 38,
        x = Math.cos(a) * d,
        y = Math.sin(a) * d;
      p.style.cssText = `left:${r.x + r.width / 2}px;top:${r.y + r.height / 2}px;--x:${x}px;--y:${y}px;--spin:${i * 47}deg`;
      $('#particles').append(p);
      p.onanimationend = () => p.remove();
      setTimeout(() => p.remove(), 850);
    }
  }
  function renderTitlebar() {
    const nav = $('#nav'),
      tools = $('#tools');
    if (nav.dataset.lang !== cfg.language) {
      nav.dataset.lang = cfg.language;
      tools.innerHTML =
        tool('theme', cfg.dark ? 'sun' : 'moon', t('theme')) +
        tool('help', 'help', t('help')) +
        '<b></b>' +
        tool('min', 'minus', t('min')) +
        tool('close', 'close', t('exit'));
      nav.innerHTML =
        '<i class="slider"></i>' +
        tabs
          .map(
            (key, i) =>
              `<button data-do="tab" data-index="${i}" aria-label="${t(key)}">${icon(symbols[i], 18)}<span>${t(key)}</span></button>`,
          )
          .join('');
      $('.brand').insertAdjacentHTML('beforeend', $('.brand .mini-heart') ? '' : pixelHeart());
    }
    const theme = tools.querySelector('[data-do=theme]');
    if (!theme.querySelector(cfg.dark ? '.i-sun' : '.i-moon'))
      theme.innerHTML = icon(cfg.dark ? 'sun' : 'moon');
    nav.style.setProperty('--pos', tab);
    $$('#nav button').forEach((el, i) => el.setAttribute('aria-pressed', String(tab === i)));
  }
  function pixelHeart() {
    return '<svg class="mini-heart" width="17" height="16" viewBox="0 0 11 10" aria-hidden="true"><path fill="currentColor" d="M1 1h1V0h2v1h1v1h1V1h1V0h2v1h1v1h1v3h-1v1H9v1H8v1H7v1H6v1H5V9H4V8H3V7H2V6H1V5H0V2h1Z"/><path fill="white" d="M2 2h2v1H3v1H2z"/></svg>';
  }
  // The little monitor's ears, eyelids, paws and orbiting sparks move independently.
  function buddy() {
    return `<svg class="buddy" viewBox="0 0 204 146" aria-hidden="true" fill="none" stroke="#000" stroke-width="3.8" stroke-linecap="round" stroke-linejoin="round">
    <g class="floats">
      <path class="glint" fill="white" d="M24 43q2 12 11 14-9 1-11 13-1-12-11-13 10-2 11-14Z"/>
      <path class="glint small" fill="white" d="M182 88q1 9 9 10-8 1-9 11-1-10-9-11 8-1 9-10Z"/>
      <path d="M47 24l-4-7m-5 16-8-3m129 0 4-6m4 15 7-2" stroke="currentColor" stroke-width="4"/>
      <path fill="var(--pink)" d="M16 105c-15-6-5-20 1-12 5-9 16-1 4 10l-3 3Z" transform="rotate(-16 16 99)" stroke-width="3"/>
      <path fill="var(--pink)" d="M180 64c-20-10-7-25 1-16 8-9 20 4 1 16Z" transform="rotate(13 181 54)" stroke-width="3.2"/>
    </g>
    <g class="pet">
     <g class="ear left-ear">
       <path fill="white" d="M75 61C53 34 57 9 68 8c14-2 20 23 23 45Z"/>
       <path stroke="var(--pink)" stroke-width="7" d="M78 44Q75 29 69 22"/>
     </g>
     <g class="ear right-ear">
       <path fill="white" d="M111 51c4-26 15-48 28-43 12 5 6 28-11 50Z"/>
       <path stroke="var(--pink)" stroke-width="7" d="M124 44q4-14 11-22"/>
     </g>
     <path fill="black" d="M52 119q-14 0-13-14l3-40q0-15 17-16l84-1q18 1 19 17l2 41q0 17-16 17Z"/>
     <path fill="white" d="M53 118q-16-1-16-16l3-38q1-18 17-19h87q16 0 16 17l2 40q0 16-17 16Z"/>
     <path fill="var(--pink)" stroke-width="3.4" d="M60 106q-12 0-11-12l2-26q0-11 12-11h73q12 0 12 11l2 26q0 12-12 12Z"/>
     <path stroke="white" stroke-width="4" d="M59 74v-4q0-5 6-5h7m6 0h1"/>
     <g class="eyes" fill="black" stroke="none"><rect x="76" y="74" width="7.5" height="13" rx="4"/><rect x="116" y="74" width="7.5" height="13" rx="4"/></g>
     <path stroke-width="3.5" d="M92 86q3 7 8 0 5 7 8 0"/>
     <path stroke="white" stroke-width="3.1" d="M67 87l-2 4m8-3-2 4m60-5-2 4m8-3-2 4"/>
     <g class="bow">
       <path fill="var(--pink)" stroke-width="3.4" d="M141 49c-12-15-16-7-16 3 0 8 6 8 16 2 12 15 19 8 19-4 0-8-8-7-19-1Z"/>
       <circle cx="142" cy="51" r="5" fill="#fff" stroke-width="3.3"/>
     </g>
    </g>
    <g class="paws" fill="white"><path d="M59 129c-10-6 2-23 13-17 10 5 7 14 2 17-4 2-11 2-15 0Z"/><path d="M126 129c-9-5-3-20 8-18 10 1 16 13 9 18-3 3-13 3-17 0Z"/></g>
    <path d="M44 131h-9m129 0h-8" stroke="currentColor"/>
   </svg>`;
  }
  function hero() {
    const { size, hz } = screenInfo.current;
    return `<section class="hero" data-pop>
       <div><h2>${icon('screen', 18)}${t('current')}</h2>
       <h1>${sizes(size)}</h1>
       <div class="meta"><strong>${t(eq(size, screenInfo.desktop.size) ? 'native' : size[0] * draft.native[1] < draft.native[0] * size[1] ? 'stretch' : 'custom')}</strong>
       <b>${ratio(size)}</b><b>${hz > 1 ? hz + ' Hz' : t('autoRate')}</b></div></div>
       ${buddy()}
    </section>`;
  }
  function allChoices() {
    return uniq([
      screenInfo.desktop.size,
      draft.stretch,
      ...cfg.custom,
      ...state.presets,
      draft.native,
      ...screenInfo.modes.map((m) => m.size),
    ]).sort(
      (a, b) =>
        Number(has(cfg.favorites, b)) - Number(has(cfg.favorites, a)) ||
        Number(!!support(b)) - Number(!!support(a)),
    );
  }
  function choices() {
    const query = search.toLowerCase().replace(/[\s×]/g, (x) => (x === '×' ? 'x' : ''));
    return allChoices()
      .filter((size) => !filterFav || has(cfg.favorites, size))
      .filter((size) =>
        (size.join('x') + ' ' + ratio(size) + ' ' + (support(size)?.hz || '') + 'hz').includes(query),
      );
  }
  function heart(size) {
    const saved = has(cfg.favorites, size);
    return tool(
      'favorite',
      'heart',
      t(saved ? 'unfavorite' : 'favorite'),
      `data-size="${size.join('x')}" aria-pressed="${saved}"`,
    );
  }
  function deck() {
    const mode = support(selected);
    return `<div class="deck">
      ${tool('stepBack', 'left', t('prev'))}
      <div class="ticket"><button data-do="browse" ${attr(t('choose'))}><span class="value">${sizes(selected)}</span>
      <span class="ticket-meta"><b>${ratio(selected)}</b>${rate(mode)}</span></button>${heart(selected)}</div>
      ${tool('stepForward', 'right', t('next'))}
    </div>`;
  }
  function presets() {
    if (browsing)
      return `<section class="library">
    <div class="bar" data-pop>
     <div class="actions">${tool('back', 'left', t('back'))}<h2>${t('all')}</h2></div>
     <div class="actions"><div id="searchBox" class="${search ? 'expanded' : ''}">${tool('search', 'search', t('search'))}
       <input id="query" type="search" autocomplete="off" placeholder="1440, 4:3, 180Hz" aria-label="${t('search')}" value="${esc(search)}"></div>
       ${tool('favorites', 'heart', t('favorites'), `aria-pressed="${filterFav}"`)}
       ${tool('view', list ? 'grid' : 'list', t('view'))}
       ${tool('custom', 'plus', t('custom'))}
     </div>
    </div><div id="cards"></div><div id="pager"></div>
   </section>`;
    return `<section class="home">
     ${hero()}
     <div class="deck-label" data-pop><h2>${t('preset')}</h2><button class="more" data-do="browse">${t('all')} ${icon('right', 16)}</button></div>
     <div id="deck" data-pop>${deck()}</div>
    </section>`;
  }
  function cards(dir = 0) {
    const arr = choices(),
      per = list ? 4 : 6;
    const count = Math.ceil(arr.length / per);
    page = Math.max(0, Math.min(page, count - 1));
    const wrap = $('#cards');
    wrap.className = list ? 'rows' : 'tiles';
    wrap.innerHTML =
      arr
        .slice(page * per, (page + 1) * per)
        .map((size) => {
          const mode = support(size),
            native = eq(size, screenInfo.desktop.size),
            custom = has(cfg.custom, size);
          const id = size.join('x'),
            label = !mode ? t('unavailable') : native ? t('native') : custom ? t('custom') : rate(mode);
          return `<div class="card ${eq(selected, size) ? 'active' : ''} ${mode ? '' : 'unsupported'}" data-pop>
      <button class="pick" data-do="pick" data-size="${id}" aria-pressed="${eq(selected, size)}">
        <span class="shape" style="--ratio:${size[0] / size[1]}"></span>
        <span><strong>${fmt(size)}</strong><small>${ratio(size)}<b>${label}</b></small></span>
      </button>
      <div class="card-tools">${custom ? tool('delete', 'close', t('remove'), `data-size="${id}"`) : ''}${heart(size)}</div>
    </div>`;
        })
        .join('') ||
      `<div class="empty">${icon(filterFav ? 'heart' : 'search', 28)}${t(filterFav ? 'noHearts' : 'noMatch')}</div>`;
    const start = Math.max(0, Math.min(count - 5, page - 2));
    $('#pager').innerHTML =
      count < 2
        ? ''
        : tool('prev', 'left', t('prev'), !page ? 'disabled' : '') +
          `<div class="pages">${Array.from({ length: Math.min(count, 5) }, (_, i) => `<button data-do="page" data-index="${start + i}" aria-pressed="${start + i === page}"><span>${start + i + 1}</span></button>`).join('')}</div>` +
          tool('next', 'right', t('next'), page >= count - 1 ? 'disabled' : '');
    if (dir) assemble(wrap, dir);
  }
  function jumpTo(size) {
    page = Math.floor(
      Math.max(
        0,
        choices().findIndex((s) => eq(s, size)),
      ) / (list ? 4 : 6),
    );
  }
  function move(step) {
    const arr = allChoices().filter((size) => support(size) || eq(selected, size));
    const i = arr.findIndex((s) => eq(s, selected));
    selected = arr[(i + step + arr.length) % arr.length];
    const before = $('.ticket button');
    const ghost = before.cloneNode(true);
    ghost.removeAttribute('data-do');
    ghost.inert = true;
    ghost.className = 'ghost';
    const old = $('#deck');
    old.innerHTML = deck();
    $('.ticket').append(ghost);
    const leaving = bounce(
      ghost,
      [
        { transform: 'none' },
        { transform: `translateX(${-step * 66}%) scale(.66) rotate(${-step * 14}deg)`, opacity: 0 },
      ],
      214,
    );
    if (leaving) leaving.onfinish = () => ghost.remove();
    else ghost.remove();
    bounce(
      $('.ticket button'),
      [
        { transform: `translateX(${step * 64}%) scale(.66) rotate(${step * 12}deg)`, opacity: 0 },
        { transform: `translateX(${step * -5}%) scale(1.07)`, opacity: 1, offset: 0.55 },
        { transform: 'none' },
      ],
      385,
    );
    const btn = step < 0 ? $('.deck [data-do=stepBack]') : $('.deck [data-do=stepForward]');
    bounce(btn, [{ transform: 'scale(.72)' }, { transform: 'scale(1.12)' }, { transform: 'none' }], 280);
    btn.focus({ preventScroll: true });
    footer();
  }

  function switcher(on, op, key) {
    return `<button type="button" class="switch" role="switch" aria-checked="${on}" data-do="${op}" data-key="${key}" ${attr(t(key))}><i></i></button>`;
  }
  function footer(build = false) {
    const hot = state.running;
    const quick = `<div class="quick"><button data-do="hotkey"><kbd>${esc(state.profile.key)}</kbd><span>${t('hotkey')}</span></button>${switcher(hot, 'quick', hot ? 'stop' : 'start')}</div>`;
    const status = `<div class="status">${icon('pulse', 18)}<div><b>VALORANT</b><span>${t(state.game ? 'gameYes' : 'gameNo')}</span></div></div>`;
    const restore = tool('restore', 'restore', t('restore'));
    const apply = btn(
      'apply',
      `<span>${t(eq(selected, screenInfo.current.size) ? 'reapply' : 'apply')}${browsing ? '  ' + fmt(selected) : ''}</span>${icon('arrow', 21)}`,
      'primary apply' + (browsing ? ' named' : ''),
      attr(fmt(selected)),
    );
    const run = btn(
      hot ? 'stop' : 'start',
      icon(hot ? 'pause' : 'play') + t(hot ? 'stop' : 'start'),
      'primary',
    );
    const bar = $('#footer');
    bar.innerHTML = [
      quick + `<div class="actions">${restore}${apply}</div>`,
      status + run,
      btn('refresh', icon('restore') + t('refresh'), 'soft') +
        btn('settings', t('windows') + icon('out'), 'primary'),
      `<span class="version">PINKPEEK v${state.version}</span>` +
        btn('help', icon('help') + t('help'), 'soft'),
    ][tab];
    if (build)
      [...bar.children].forEach((el, i) =>
        bounce(
          el,
          [
            { opacity: 0, transform: 'translateY(14px) scale(.8)' },
            { opacity: 1, transform: 'translateY(-3px) scale(1.03)', offset: 0.62 },
            { transform: 'none' },
          ],
          340,
          130 + i * 48,
        ),
      );
  }
  function select(field, values, selected, disabled = '') {
    return `<span class="select"><select id="${field}" aria-label="${t(field === 'screen' ? 'active' : field)}" ${disabled}>
    ${values.map(([id, label]) => `<option value="${esc(id)}" ${id === selected ? 'selected' : ''}>${esc(label)}</option>`).join('')}</select>${icon('down', 15)}</span>`;
  }
  const row = (label, content, sub = '') =>
    `<div class="row"><div><strong>${label}</strong>${sub ? `<p>${sub}</p>` : ''}</div>${content}</div>`;
  const pref = (key, sub = '') => row(t(key), switcher(cfg[key], 'pref', key), sub);
  function fold(id, ic, label, summary, content) {
    const opened = foldState.get(tab) === id;
    return `<div class="fold ${opened ? 'open' : ''}" data-pop data-fold="${id}">
     <button class="fold-head" data-do="fold" data-key="${id}" aria-expanded="${opened}" aria-controls="group-${id}">
       <span class="badge">${icon(ic, 21)}</span><strong>${label}</strong>
       <small data-summary="${id}">${summary}</small>${icon('down', 18)}
     </button>
     <div class="fold-slot" id="group-${id}" ${opened ? '' : 'inert'}><div><div class="contents">${content}</div></div></div>
   </div>`;
  }
  function toggleFold(button) {
    const id = button.dataset.key,
      parent = button.closest('.fold'),
      open = !parent.classList.contains('open');
    foldState.set(tab, open ? id : null);
    $$('.fold').forEach((el) => {
      const active = el === parent && open;
      el.classList.toggle('open', active);
      el.querySelector('.fold-head').setAttribute('aria-expanded', String(active));
      el.querySelector('.fold-slot').inert = !active;
      if (active) {
        [...el.querySelector('.contents').children].forEach((child, i) =>
          bounce(
            child,
            [
              { opacity: 0, transform: 'translateY(-8px) scale(.93)' },
              { transform: 'translateY(2px) scale(1.02)', opacity: 1, offset: 0.71 },
              { transform: 'none' },
            ],
            274,
            52 + i * 33,
          ),
        );
        const container = $('main');
        const settle = () => {
          if (el.isConnected && el.classList.contains('open')) {
            const overflow =
              el.getBoundingClientRect().bottom - container.getBoundingClientRect().bottom + 12;
            if (overflow > 1)
              container.scrollBy({ top: overflow, behavior: cfg.motion === 'off' ? 'instant' : 'smooth' });
          }
        };
        setTimeout(settle, cfg.motion === 'off' ? 0 : cfg.motion === 'fast' ? 210 : 365);
      }
    });
  }
  function hotkey() {
    const options = allChoices().map((size) => [
      size.join('x'),
      fmt(size) + '  (' + (support(size) ? ratio(size) : t('unavailable')) + ')',
    ]);
    const names = Object.keys(state.keys).sort((a, b) => a.localeCompare(b, 'en', { numeric: true }));
    return `<section class="pane hot">
      <div class="keypad" data-pop>
        <div class="keyview"><kbd>${esc(draft.key)}</kbd></div>
        <div><h2>${t('key')}</h2>${select(
          'key',
          names.map((k) => [k, k]),
          draft.key,
          locked(),
        )}</div>
        <b class="flag ${state.running ? 'live' : ''}">${t(state.running ? 'running' : 'stopped')}</b>
      </div>
      ${fold(
        'pair',
        'swap',
        t('pair'),
        fmt(draft.stretch),
        row(t('native'), select('native', options, draft.native.join('x'), locked())) +
          row(t('stretch'), select('stretch', options, draft.stretch.join('x'), locked())),
      )}
      ${fold(
        'focus',
        'fit',
        t('focus'),
        cfg.refocus ? cfg.delay + ' ms' : t('off'),
        pref('refocus', t('focusHint')) +
          row(
            t('delay'),
            `<div class="delay"><input aria-label="${t('delay')}" type="range" min="80" max="600" step="20" value="${cfg.delay}" id="delay" ${cfg.refocus ? '' : 'disabled'}><output>${cfg.delay} ms</output></div>`,
          ),
      )}
    </section>`;
  }
  function monitors() {
    const enabled = state.devices.some((d) => d.enabled);
    return `<section class="pane">
      <div class="monitor" data-pop><span class="big-icon">${icon('monitors', 40)}</span><div><h2>${t('active')}</h2>
      ${select(
        'screen',
        state.screens.map((d, i) => [d.id, `${i + 1}. ${d.name || t('display')} (${fmt(d.current.size)})`]),
        screenInfo.id,
        locked(),
      )}</div></div>
      ${fold('graphics', 'screen', t('graphics'), '', row(esc(screenInfo.gpu), btn('graphics', t('open') + icon('out', 16), 'small')))}
      ${fold(
        'devices',
        'shield',
        t('deviceList'),
        String(state.devices.length),
        state.devices
          .map((d, i) =>
            row(
              esc(d.name || d.id),
              btn(
                'device',
                t(d.enabled ? 'disable' : 'enable'),
                'small ' + (d.enabled ? '' : 'primary'),
                `data-index="${i}" ${locked()}`,
              ),
              t(d.enabled ? 'deviceOn' : 'deviceOff'),
            ),
          )
          .join('') +
          (state.devices.length
            ? row(
                state.running ? t('stopFirst') : t('admin'),
                enabled ? btn('disableAll', t('disableAll'), 'small', locked()) : '',
              )
            : `<p>${t('none')}</p>`),
      )}
    </section>`;
  }
  const speeds = ['smooth', 'fast', 'off'];
  function settings() {
    const motion = `<div class="segments" style="--pos:${speeds.indexOf(cfg.motion)}"><i class="slider"></i>${speeds.map((id) => `<button data-do="motion" data-key="${id}" aria-pressed="${cfg.motion === id}">${t(id)}</button>`).join('')}</div>`;
    return `<section class="pane prefs">
      ${fold(
        'language',
        'globe',
        t('language'),
        titleWord(cfg.language),
        `<div id="language">${Object.entries(langNames)
          .map(
            ([id, label]) =>
              `<button lang="${id}" data-do="language" data-key="${id}" aria-pressed="${cfg.language === id}">${label}${icon('check', 16)}</button>`,
          )
          .join('')}</div>`,
      )}
      ${fold('look', 'palette', t('look'), t(cfg.dark ? 'darkLabel' : 'lightLabel'), pref('dark') + pref('effects'))}
      ${fold('motion', 'sparkle', t('motion'), t(cfg.motion), row(t('speed'), motion))}
      ${fold('launch', 'rocket', t('launch'), '', pref('startup') + pref('tray') + pref('minimize') + pref('auto'))}
   </section>`;
  }
  function closeDialog() {
    $('#modal').close();
    dialogKind = '';
    clearInterval(guardTimer);
  }
  function modal(kind, title, body, actions = '') {
    const el = $('#modal');
    dialogKind = kind;
    el.innerHTML = `<div class="bar"><h2 id="modalHeading">${title}</h2>${kind === 'guard' ? '' : tool('dismiss', 'close', t('close'))}</div>${body}${actions ? `<div class="dialog-actions">${actions}</div>` : ''}`;
    el.setAttribute('aria-labelledby', 'modalHeading');
    if (!el.open) el.showModal();
  }
  function help() {
    modal(
      'help',
      t('help'),
      `<div class="faq">${['Setup', 'Toggle', 'Crop', 'Mode', 'Restore']
        .map(
          (topic, i) =>
            `<details name="help" data-pop><summary>${t('q' + topic)}${icon('plus', 17)}</summary><p>${t('a' + topic)}</p></details>`,
        )
        .join('')}</div>`,
    );
    assemble($('#modal'));
  }
  function custom() {
    const [w, h] = selected;
    modal(
      'custom',
      t('newPreset'),
      `<div class="dimensions"><label>${t('width')}<input type="number" id="width" min="10" max="99999" value="${w}"></label>×<label>${t('height')}<input type="number" id="height" min="10" max="99999" value="${h}"></label></div>
     <p id="customNote"></p>`,
      btn('save', t('save'), 'soft') + btn('once', t('once') + icon('arrow'), 'primary'),
    );
    updateCustom();
    $('#width').select();
  }
  function updateCustom() {
    const size = [$('#width').valueAsNumber, $('#height').valueAsNumber];
    const valid = size.every((x) => Number.isInteger(x) && x >= 10 && x <= 99999);
    const m = valid && support(size),
      dup = has(cfg.custom, size) || has(state.presets, size);
    $('#modal [data-do=save]').disabled = !valid || dup;
    $('#modal [data-do=once]').disabled = !valid;
    $('#customNote').textContent = t(!valid ? 'invalid' : !m ? 'register' : dup ? 'duplicate' : 'savable');
    return size;
  }
  function confirmDisable(ids) {
    disableIds = ids;
    modal(
      'confirm',
      t('confirm'),
      `<p>${t('confirmNote')}</p>`,
      btn('dismiss', t('cancel'), 'soft') + btn('disable', icon('shield') + t('disable'), 'primary'),
    );
  }
  function guard() {
    clearInterval(guardTimer);
    modal(
      'guard',
      t('guard'),
      '<p id="seconds"></p>',
      btn('revert', t('revert'), 'soft') + btn('keep', t('keep'), 'primary'),
    );
    const end = Date.now() + 15000;
    function tick() {
      const s = Math.max(0, Math.ceil((end - Date.now()) / 1000));
      $('#seconds').textContent = t('seconds').replace('{s}', s);
    }
    tick();
    guardTimer = setInterval(tick, 250);
  }
  function render(build = false) {
    renderTitlebar();
    const main = $('#main'),
      scroll = build ? 0 : main.scrollTop;
    main.innerHTML = [presets, hotkey, monitors, settings][tab]();
    if (tab === 0 && browsing) cards();
    main.scrollTop = scroll;
    if (build) assemble(main, direction);
    footer(build);
  }
  function navigate(i) {
    if (tab === i && !browsing) return;
    direction = i > tab ? 1 : -1;
    tab = i;
    browsing = false;
    render(true);
    bounce(
      $('#nav .slider'),
      [
        { scale: '1 1' },
        { scale: '1.1 .86', offset: 0.27 },
        { scale: '.95 1.07', offset: 0.75 },
        { scale: '1' },
      ],
      405,
    );
    if (tab === 1 || tab === 2) request('refresh');
  }
  function browse(on) {
    direction = on ? 1 : -1;
    browsing = on;
    if (on) {
      search = '';
      filterFav = false;
      jumpTo(selected);
    }
    render(true);
  }
  function describeError(err, op) {
    const known = [
      [/No active screen/, 'noScreen'],
      [/Hotkey paused|Hotkey stopped/, 'paused'],
      [/Display disconnected/, 'lost'],
      [/Stop the hotkey/, 'stopFirst'],
      [/two different/, 'pairError'],
      [/[Ss]hortcut/, 'shortcutError'],
      [/already exists/, 'duplicate'],
      [/Remove a custom/, 'presetLimit'],
      [/graphics settings/, 'graphicsError'],
      [/blocked focus/, 'blocked'],
      [/Use Alt/, 'returnGame'],
      [/VALORANT|Display bounds/, 'fitError'],
      [/settle|Windows rejected|display changed/, 'modeError'],
      [/Administrator/, 'uacError'],
      [/previous monitor|Confirm or revert/, 'pendingError'],
      [/monitor|device|timer/i, 'deviceError'],
    ];
    const key =
      known.find(([re]) => re.test(err))?.[1] ||
      (['preferences', 'save', 'favorite', 'delete'].includes(op) ? 'settingsError' : 'operationError');
    return (
      t(key) +
      (err.includes('Restore failed')
        ? ' ' + t('restoreError')
        : err.includes('Previous mode restored')
          ? ' ' + t('rolledBack')
          : '')
    );
  }
  function syncPrefs() {
    renderTitlebar();
    if ($('#delay')) $('#delay').disabled = !cfg.refocus;
    $$('[data-do=pref]').forEach((el) => el.setAttribute('aria-checked', String(cfg[el.dataset.key])));
    for (const [id, value] of Object.entries({
      focus: cfg.refocus ? cfg.delay + ' ms' : t('off'),
      motion: t(cfg.motion),
      look: t(cfg.dark ? 'darkLabel' : 'lightLabel'),
    })) {
      const el = $(`[data-summary="${id}"]`);
      if (el) el.textContent = value;
    }
  }
  window.receive = ({ state: next, op, error, message, language }) => {
    busy = false;
    delete root.dataset.busy;
    if (!next) {
      cfg ??= { language: language || 'en', motion: 'smooth', effects: true };
      applyTheme();
      renderTitlebar();
      $('#main').innerHTML =
        `<div class="empty">${t('noScreen')}${btn('refresh', t('retry'), 'primary')}</div>`;
      $('#footer').innerHTML = '';
      return;
    }
    const fresh = !state || next.screen !== state.screen || !$('#main section');
    const first = !state;
    const changedLanguage =
      cfg?.language !== next.config.language || $('#nav').dataset.lang !== next.config.language;
    const previous = state;
    state = next;
    cfg = next.config;
    screenInfo = state.screens.find((s) => s.id === state.screen);
    applyTheme();
    if (fresh || op === 'start' || op === 'stop' || state.running) draft = structuredClone(state.profile);
    if (fresh) {
      selected = draft.stretch;
      search = '';
      filterFav = false;
      page = 0;
      jumpTo(selected);
    }
    if (!error && op === 'save') {
      selected = pendingSize;
      filterFav = false;
      search = '';
      jumpTo(selected);
    }
    if (!error && op === 'delete' && eq(selected, pendingSize)) selected = state.profile.stretch;
    if (op === 'apply' && !error && pendingSize) selected = pendingSize;
    if (op === 'restore' && !error) selected = screenInfo.current.size;
    if ((op === 'apply' || op === 'restore') && !error) jumpTo(selected);
    if (fresh || changedLanguage || error) {
      render(fresh || changedLanguage);
      if (first)
        [$('.brand'), ...$$('#tools button'), $('#nav')].forEach((el, i) =>
          bounce(
            el,
            [
              { opacity: 0, translate: '0 -14px', scale: '.75' },
              { opacity: 1, translate: '0 2px', scale: '1.05', offset: 0.62 },
              { translate: '0', scale: '1' },
            ],
            380,
            i * 25,
          ),
        );
    } else if (op === 'preferences') syncPrefs();
    else if (op === 'refresh' && JSON.stringify(state) === JSON.stringify(previous)) {
    } else if (op === 'favorite' && tab === 0) {
      if (browsing) cards();
      else {
        const button = $('.ticket .tool');
        button.outerHTML = heart(selected);
        bounce(
          $('.ticket .tool'),
          [{ transform: 'scale(.42)' }, { transform: 'scale(1.36)' }, { transform: 'none' }],
          365,
        );
      }
    } else if ((op === 'start' || op === 'stop') && tab === 0) {
      const quick = $('[data-do=quick]');
      quick.setAttribute('aria-checked', String(state.running));
      quick.title = t(state.running ? 'stop' : 'start');
      quick.setAttribute('aria-label', quick.title);
      if (op === 'stop') {
        if (!browsing) $('.hero').outerHTML = hero();
        $('[data-do=apply] span').textContent =
          t(eq(selected, screenInfo.current.size) ? 'reapply' : 'apply') +
          (browsing ? '  ' + fmt(selected) : '');
      }
    } else render();
    if (
      state.pending?.length &&
      !state.guarded &&
      !dialogKind &&
      ['init', 'devices', 'resolve', 'timeout'].includes(op)
    ) {
      modal(
        'recover',
        t('recover'),
        `<p>${t('recoveryNote')}</p>`,
        btn('acknowledge', t('keep'), 'soft') + btn('recover', t('revert'), 'primary'),
      );
    } else if (state.guarded && dialogKind !== 'guard') guard();
    else if (!state.guarded && dialogKind === 'guard') closeDialog();
    if (error) {
      if (error === 'Unsupported resolution') {
        modal(
          'gpu',
          t('unsupported'),
          `<p>${esc(screenInfo.gpu)}</p><p>${t('aMode')}</p>`,
          btn('dismiss', t('cancel'), 'soft') + btn('graphics', t('graphics') + icon('out', 16), 'primary'),
        );
      } else toast(describeError(error, op), true);
    } else if (message) {
      if (Object.hasOwn(copy, message))
        toast(t(message) + (message === 'applied' ? '  ' + fmt(screenInfo.current.size) : ''));
      else toast(describeError(message, op), true);
    }
  };
  document.addEventListener('click', (e) => {
    const b = e.target.closest('button');
    if (!b || b.disabled) return;
    const { do: op, size, key, index } = b.dataset;
    if (busy && !['close', 'min', 'dismiss', 'tab', 'fold', 'browse', 'back'].includes(op)) return;
    if (!state && !['close', 'min', 'refresh'].includes(op)) return;
    const ix = Number(index);
    switch (op) {
      case 'browse':
        browse(true);
        break;
      case 'back':
        browse(false);
        break;
      case 'stepBack':
        move(-1);
        break;
      case 'stepForward':
        move(1);
        break;
      case 'fold':
        toggleFold(b);
        break;
      case 'language':
        if (key !== cfg.language) preferences({ language: key });
        break;
      case 'tab':
        navigate(ix);
        break;
      case 'theme':
        preferences({ dark: !cfg.dark });
        break;
      case 'motion':
        b.parentNode.style.setProperty('--pos', ['smooth', 'fast', 'off'].indexOf(key));
        $$('.segments button').forEach((el) => el.setAttribute('aria-pressed', String(el === b)));
        preferences({ motion: key });
        break;
      case 'pref':
        b.setAttribute('aria-checked', String(!cfg[key]));
        if (key === 'effects' && !cfg.effects) {
          cfg.effects = true;
          burst(b);
          cfg.effects = false;
        }
        preferences({ [key]: !cfg[key] });
        break;
      case 'view':
        list = !list;
        page = 0;
        render();
        assemble($('#cards'));
        break;
      case 'favorites':
        filterFav = !filterFav;
        page = 0;
        render();
        assemble($('#cards'));
        break;
      case 'favorite':
        burst(b);
        request('favorite', { size: parse(size) });
        break;
      case 'delete':
        pendingSize = parse(size);
        request('delete', { size: pendingSize });
        break;
      case 'page':
      case 'prev':
      case 'next': {
        const prev = page;
        page = op === 'page' ? ix : page + (op === 'prev' ? -1 : 1);
        cards(Math.sign(page - prev));
        break;
      }
      case 'pick': {
        selected = parse(size);
        $$('.card').forEach((el) => {
          const active = el === b.parentNode;
          el.classList.toggle('active', active);
          el.querySelector('.pick').setAttribute('aria-pressed', String(active));
        });
        bounce(b.querySelector('strong'), [{ scale: '.9' }, { scale: '1.1' }, { scale: '1' }], 310);
        footer();
        if (e.detail === 2) request('apply', { size: (pendingSize = selected) });
        break;
      }
      case 'search':
        if ($('#searchBox').classList.contains('expanded')) {
          search = '';
          $('#query').value = '';
          page = 0;
          cards();
          $('#searchBox').classList.remove('expanded');
        } else {
          $('#searchBox').classList.add('expanded');
          $('#query').focus();
        }
        break;
      case 'hotkey':
        navigate(1);
        break;
      case 'quick':
        request(state.running ? 'stop' : 'start', { profile: state.profile });
        break;
      case 'start':
        request('start', { profile: draft });
        break;
      case 'apply':
        request('apply', { size: (pendingSize = selected) });
        break;
      case 'custom':
        custom();
        break;
      case 'once':
      case 'save':
        pendingSize = updateCustom();
        closeDialog();
        request(op === 'save' ? 'save' : 'apply', { size: pendingSize });
        break;
      case 'device': {
        const d = state.devices[ix];
        if (d.enabled) confirmDisable([d.id]);
        else request('devices', { ids: [d.id], enable: true });
        break;
      }
      case 'acknowledge':
        closeDialog();
        request('acknowledge');
        break;
      case 'recover':
        closeDialog();
        request('devices', { ids: state.pending, enable: true });
        break;
      case 'disableAll':
        confirmDisable(state.devices.filter((d) => d.enabled).map((d) => d.id));
        break;
      case 'disable':
        closeDialog();
        request('devices', { ids: disableIds, enable: false });
        break;
      case 'keep':
      case 'revert':
        request('resolve', { keep: op === 'keep' });
        break;
      case 'help':
        help();
        break;
      case 'dismiss':
        closeDialog();
        break;
      case 'graphics':
        closeDialog();
        request('graphics');
        break;
      case 'min':
      case 'close': {
        const duration = cfg.motion === 'off' ? 0 : cfg.motion === 'fast' ? 75 : 145;
        if (duration) {
          b.animate(
            op === 'close'
              ? [{ transform: 'rotate(0)' }, { transform: 'rotate(90deg) scale(.7)' }]
              : [{ transform: 'none' }, { transform: 'translateY(6px) scale(.8)' }],
            { duration },
          );
          setTimeout(() => request(op), duration);
        } else request(op);
        break;
      }
      case 'restore':
      case 'stop':
      case 'refresh':
      case 'settings':
        request(op);
        break;
    }
  });
  document.addEventListener('input', ({ target: el }) => {
    if (el.id === 'query') {
      search = el.value;
      page = 0;
      cards();
    }
    if (el.id === 'width' || el.id === 'height') updateCustom();
    if (el.id === 'delay') $('output').value = el.value + ' ms';
  });
  document.addEventListener('change', ({ target: el }) => {
    switch (el.id) {
      case 'key':
      case 'stretch':
      case 'native':
        draft[el.id] = el.id === 'key' ? el.value : parse(el.value);
        if (el.id === 'key') {
          $('.keyview kbd').textContent = el.value;
          bounce(
            $('.keyview kbd'),
            [
              { transform: 'rotateY(-86deg) scale(1.05)' },
              { transform: 'rotateY(15deg)' },
              { transform: 'none' },
            ],
            340,
          );
        }
        if (el.id === 'stretch') $('[data-summary=pair]').textContent = fmt(draft.stretch);
        break;
      case 'screen':
        request('screen', { id: el.value });
        break;

      case 'delay':
        preferences({ delay: Number(el.value) });
        break;
    }
  });
  $('#modal').addEventListener('cancel', (e) => {
    e.preventDefault();
    if (dialogKind !== 'guard') closeDialog();
  });
  document.addEventListener('keydown', (e) => {
    if (e.ctrlKey && e.key === 'f' && state && !$('#modal').open) {
      e.preventDefault();
      if (tab !== 0) navigate(0);
      if (!browsing) browse(true);
      $('#searchBox').classList.add('expanded');
      $('#query').focus();
    }
    if (e.key === 'Escape' && $('#searchBox.expanded') && !$('#modal').open) {
      $('[data-do=search]').click();
      $('[data-do=search]').focus();
      return;
    }
    if (state && tab === 0 && !$('#modal').open && !busy) {
      if (e.key === 'Escape' && browsing && !$('#searchBox.expanded') && !e.target.matches('input'))
        browse(false);
      if (!browsing && ['ArrowRight', 'ArrowLeft'].includes(e.key)) {
        e.preventDefault();
        move(e.key === 'ArrowRight' ? 1 : -1);
      }
    }
    if (e.key === 'Enter' && e.target.matches('.pick')) {
      e.preventDefault();
      selected = parse(e.target.dataset.size);
      $('[data-do=apply]').click();
    }
  });
  document.addEventListener('pointerover', (e) => {
    if (!state || !cfg.effects || cfg.motion === 'off') return;
    const buddy = e.target.closest('.buddy');
    if (!buddy || buddy.contains(e.relatedTarget) || buddy.classList.contains('hop')) return;
    buddy.classList.add('hop');
    setTimeout(() => buddy.classList.remove('hop'), 680);
  });
  $('#title').addEventListener('mousedown', (e) => {
    if (e.button === 0 && !e.target.closest('button')) request('drag');
  });
  document.addEventListener('dragstart', (e) => e.preventDefault());
  window.addEventListener('focus', () => {
    if (state && !busy && !dialogKind && !state.guarded) request('refresh');
  });
  window.runSmoke = async () => {
    await $('.brand img').decode();
    await document.fonts.ready;
    const parts = [];
    for (const id of Object.keys(langNames)) {
      cfg.language = id;
      applyTheme();
      for (let i = 0; i < 4; i++) {
        tab = i;
        render();
        parts.push($('#main').innerText.trim().length);
      }
      help();
      closeDialog();
      custom();
      closeDialog();
      tab = 0;
      browsing = true;
      render();
      parts.push($('#cards').innerText.trim().length);
      browsing = false;
    }
    await document.fonts.ready;
    const ok =
      parts.every((n) => n > 5) &&
      $('#tools [data-do=close]') &&
      $('#tools [data-do=min]') &&
      $('.brand img').naturalWidth > 0;
    request('smoke', {
      id:
        (ok ? 'OK ' : 'FAILED ') +
        JSON.stringify({ parts, display: screenInfo.current.size, mode: !!support([1440, 1080]) }),
    });
  };
  request('init');
})();

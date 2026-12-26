// The base in the browser. It asks the program (src/ask.rs) the same questions as the tab in Herdr; model.js is the tab's own.
import { above, ago, colorOf, documents, kindOf, model, newest, recent, rows, sizeOf, target, tree } from './model.js';
import { Graph, night } from './graph.js';

// The program writes its language into the page.
const ru = document.documentElement.lang === 'ru';
const L = (en, r) => (ru ? r : en);
const count = (n, en, [one, two, five]) => {
  const d = n % 10;
  const teen = n % 100 > 10 && n % 100 < 20;
  return `${n} ${ru ? (teen || !d || d > 4 ? five : d === 1 ? one : two) : n === 1 ? en : `${en}s`}`;
};
const $ = id => document.getElementById(id);
// el('div.row', { onclick }, 'text', child)
const el = (kind, more = {}, ...kids) => {
  const [tag, ...names] = kind.split('.');
  const x = document.createElement(tag);
  if (names.length) x.className = names.join(' ');
  for (const [k, v] of Object.entries(more)) if (v !== undefined && (v !== false || k.startsWith('aria-'))) k.startsWith('on') ? (x[k] = v) : x.setAttribute(k, v);
  x.append(...kids.flat().filter(k => k !== null && k !== undefined && k !== false));
  return x;
};
const draw = d => {
  const s = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  s.setAttribute('viewBox', '0 0 24 24');
  for (const one of d) {
    const p = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    p.setAttribute('d', one);
    s.append(p);
  }
  return s;
};
const ICON = { right: ['m9 6 6 6-6 6'], down: ['m6 9 6 6 6-6'], left: ['m15 6-6 6 6 6'], x: ['M6 6l12 12', 'M18 6 6 18'], side: ['M4 5h16v14H4z', 'M10 5v14'], wide: ['M8 4H4v4', 'M16 4h4v4', 'M8 20H4v-4', 'M16 20h4v-4'], archive: ['M3 5h18v4H3z', 'M5 9v10h14V9', 'M10 13h4'], check: ['m5 12 5 5 9-10'], file: ['M14 3H6v18h12V7z', 'M14 3v4h4', 'M9 13h6', 'M9 17h6'], plus: ['M12 5v14', 'M5 12h14'] };

const state = { m: null, tab: 'pages', open: new Set(), found: null, page: null, stamp: null, bases: [], trail: 0 };

async function ask(question, data = {}) {
  let r;
  try {
    r = await fetch('/ask', { method: 'POST', body: JSON.stringify({ ask: question, ...data }) });
  } catch {
    throw new Error(L('The program has stopped. Start it again: wiki-kit open', 'Программа остановилась. Запусти снова: wiki-kit open'));
  }
  if (!r.ok) throw new Error(await r.text());
  const a = await r.json();
  if (a.error) throw new Error(a.error);
  return a;
}
let hush;
const say = text => {
  $('say').textContent = text;
  $('say').hidden = !text;
  clearTimeout(hush);
  if (text) hush = setTimeout(() => say(''), 5000);
};

const graph = new Graph($('map'), i => (i < 0 ? go('') : go(state.m.pages[i].path)));
const color = group => colorOf(state.m, group, night.matches, 'var(--dim)');
const dot = group => el('span.dot', { style: `background:${color(group)}` });
const goTo = (path, extra = '') => `#/page/${encodeURIComponent(path)}${extra}`;
function go(path, extra) {
  const to = path ? goTo(path, extra) : '#/';
  if (location.hash === to) route();
  else location.hash = to;
}

// --- The list on the left

function row({ mark, name, sub, side, press, path, dim }) {
  return el('button.row', { onclick: press, title: path, 'aria-current': path && path === state.page?.path ? 'page' : undefined, 'data-path': path }, mark, el('div', {}, el(`div.name${dim ? '.aside' : ''}`, {}, name), sub && el('div.sub', {}, sub)), side);
}
const read = (p, extra) => () => {
  go(p.path, extra);
  if (!matchMedia('(max-width: 640px)').matches) return;
  // On a phone the list gives its place to the page and takes it back.
  state.back = true;
  document.body.classList.add('closed');
};
const when = ms => {
  const [n, unit] = ago(ms);
  return unit === 'now' ? L('now', 'сейчас') : `${n} ${{ min: L('min', 'мин'), hour: L('h', 'ч'), day: L('d', 'дн'), month: L('mo', 'мес') }[unit]}`;
};
const fileAt = path => `/file?path=${encodeURIComponent(path)}&base=${encodeURIComponent(state.m.base.name)}`;
// A document opens in a tab of its own, what the browser cannot show is saved. The page about it is one press away.
function doc(f) {
  const [n, unit] = sizeOf(f.size);
  const size = `${String(n).replace('.', L('.', ','))} ${{ B: L('B', 'Б'), KB: L('KB', 'КБ'), MB: L('MB', 'МБ') }[unit]}`;
  return el('div.doc', {}, el('a.row', { href: fileAt(f.path), target: '_blank', rel: 'noreferrer', title: f.path }, draw(ICON.file), el('div', {}, el('div.name', {}, f.name), el('div.sub', {}, [kindOf(f.name), size, f.page === undefined ? null : f.page?.title ?? L('no page tells about it', 'о нём нет страницы')].filter(Boolean).join(' · ')))), f.page && el('button.icon', { onclick: read(f.page), title: L('What it says', 'Что в нём'), 'aria-label': L('What it says', 'Что в нём') }, draw(ICON.right)));
}
function list() {
  const { m } = state;
  const out = [];
  // The page that is open: its row must be there at once.
  let here = 0;
  if (!m) return $('list').replaceChildren(...start());
  if (state.found) {
    const docs = (state.found.files ?? []).map(path => m.fileAt.get(path)).filter(Boolean);
    if (docs.length) out.push(el('div.caption', {}, `${L('Files', 'Файлы')} · ${docs.length}`), ...docs.slice(0, 5).map(doc));
    if (!state.found.hits.length) docs.length || out.push(el('div.empty', {}, L('Nothing found. Fewer words or another form may help.', 'Ничего не нашлось. Попробуй меньше слов или другие.')));
    else out.push(el('div.caption', {}, L(`Found: ${state.found.total}`, `Нашлось: ${state.found.total}`)));
    state.found.hits.forEach((h, i) => out.push(el(`button.hit${i === state.pick ? '.on' : ''}`, { onclick: read(h, `?line=${h.line}`), title: h.path }, el('div.name', {}, dot(h.group), el('span', {}, h.title), h.aside && draw(ICON.archive)), h.heading && h.heading !== h.title && el('div.sub', {}, h.heading), el('p', {}, h.parts.map(([t, on]) => (on ? el('b', {}, t) : t))))));
  } else if (state.tab === 'pages') {
    for (const x of rows(state.tree, state.open)) {
      const pad = `padding-left:${10 + x.depth * 15}px`;
      if (x.dir) {
        const r = row({ mark: draw(x.open ? ICON.down : ICON.right), name: x.dir.name, side: el('span.n', {}, String(x.dir.count)), press: () => {
          if (x.open) state.open.delete(x.dir.path);
          else state.open.add(x.dir.path);
          list();
        } });
        r.style = pad;
        r.setAttribute('aria-expanded', x.open);
        out.push(r);
      } else {
        if (x.page.path === state.page?.path) here = out.length;
        out.push(() => {
          const r = row({ mark: dot(x.page.group), name: x.page.title, press: read(x.page), path: x.page.path, dim: x.page.aside });
          r.style = pad;
          return r;
        });
      }
    }
  } else if (state.tab === 'recent') for (const p of recent(m.pages, 80)) out.push(row({ mark: dot(p.group), name: p.title, sub: p.path, side: el('span.when', {}, when(p.changed)), press: read(p), path: p.path }));
  else if (state.tab === 'files') {
    const docs = documents(m.files);
    for (const f of docs) out.push(() => doc(f));
    if (!docs.length) out.push(el('div.empty', {}, L('No documents yet. Give an agent a contract, a certificate or a table and say: “keep it in the knowledge base”.', 'Документов пока нет. Дай агенту договор, справку или таблицу и скажи: «сохрани в базу знаний».')));
  } else {
    const part = (title, items) => items.length && out.push(el('div.caption', {}, `${title} · ${items.length}`), ...items.slice(0, 300));
    if (m.index) out.push(el('div.empty', {}, L(`${m.index} is out of date: wiki-kit index`, `${m.index} устарело: wiki-kit index`)));
    part(L('Broken links', 'Битые ссылки'), m.broken.map(([i, line, to, heading]) => row({ mark: el('span.dot', { style: 'background:var(--bad)' }), name: to, sub: `${m.pages[i].path}:${line}${heading ? L(' · no such heading', ' · нет такого заголовка') : ''}`, press: read(m.pages[i], `?line=${line}`) })));
    part(L('Not checked for long', 'Давно не проверяли'), m.old.map(([i, days]) => row({ mark: dot(m.pages[i].group), name: m.pages[i].title, sub: L(`${days} days ago`, `${days} дн. назад`), press: read(m.pages[i]) })));
    part(L('Pages without links', 'Страницы без связей'), m.alone.map(i => row({ mark: dot(m.pages[i].group), name: m.pages[i].title, sub: m.pages[i].path, press: read(m.pages[i]) })));
    part(L('Files without a page', 'Файлы без страницы'), m.loose.map(i => doc(m.files[i])));
    if (!out.length) out.push(el('div.empty', {}, L('All links lead somewhere', 'Все ссылки на месте')));
  }
  // The first screens at once, the rest of a long list between the frames.
  const mine = (state.filling = {});
  const next = n => out.splice(0, n).map(x => (typeof x === 'function' ? x() : x));
  const more = () => {
    if (state.filling !== mine || !out.length) return;
    $('list').append(...next(400));
    requestAnimationFrame(more);
  };
  $('list').replaceChildren(...next(Math.max(300, here + 60, Math.ceil(($('list').scrollTop + innerHeight) / 24))));
  requestAnimationFrame(more);
}
function start() {
  const input = el('input', { placeholder: '~/notes', 'aria-label': L('Folder', 'Папка') });
  const add = async e => {
    e.preventDefault();
    await act('add', { path: input.value.trim() });
  };
  return [el('div.empty', {}, state.gone ? L(`The folder of the base “${state.gone}” is gone.`, `Папки базы «${state.gone}» больше нет.`) : L('Name a folder with Markdown files. A vault of Obsidian fits as it is; nothing in the folder changes.', 'Укажи папку с файлами Markdown. Хранилище Obsidian подойдёт как есть, в папке ничего не изменится.')), el('form.path', { onsubmit: add }, input, el('button.main', {}, L('Connect', 'Подключить')))];
}
function tabs() {
  const bad = state.m ? state.m.broken.length + (state.m.index ? 1 : 0) : 0;
  $('tabs').hidden = !state.m || Boolean(state.found);
  $('tabs').replaceChildren(...[['pages', L('Pages', 'Страницы')], ['recent', L('Recent', 'Недавние')], ['files', L('Files', 'Файлы')], ['check', L('Check', 'Проверка')]].map(([id, name]) => el('button', { role: 'tab', 'aria-selected': state.tab === id, onclick: () => {
    state.tab = id;
    tabs();
    list();
    $('list').scrollTop = 0;
  } }, name, id === 'check' && bad > 0 && el('b', {}, String(bad)))));
}
async function act(what, data) {
  try {
    await ask(what, data);
    state.stamp = null;
    $('bases').hidden = true;
    await look();
  } catch (e) {
    say(e.message);
  }
}
function menu() {
  $('bases').replaceChildren(...state.bases.map(b => row({ mark: b.current ? draw(ICON.check) : el('span', { style: 'width:13px' }), name: b.name, sub: b.short, press: () => (b.current ? ($('bases').hidden = true) : act('use', { name: b.name }).then(() => go(''))) })), row({ mark: draw(ICON.plus), name: L('Connect a folder…', 'Подключить папку…'), press: () => $('bases').replaceChildren(...start()) }));
}
function legend() {
  const { m } = state;
  const chip = (on, press, ...kids) => el('button', { 'aria-pressed': on, onclick: () => {
    press();
    graph.sift();
    legend();
  } }, ...kids);
  const some = m.groups.map((g, i) => ({ ...g, i })).filter(g => g.count);
  $('legend').replaceChildren(...some.map(g => chip(!graph.off.has(g.i), () => (graph.off.has(g.i) ? graph.off.delete(g.i) : graph.off.add(g.i)), dot(g.i), g.name || (some.length > 1 ? L('others', 'остальное') : L('pages', 'страницы')), el('i', {}, String(g.count)))));
}

// --- One page

async function open(path, { line, slug } = {}) {
  const mine = (state.reading = {});
  let p;
  try {
    p = await ask('page', { path, html: true, base: state.m.base.name });
  } catch (e) {
    if (state.reading === mine) say(e.message);
    return;
  }
  if (state.reading !== mine) return;
  const fresh = state.page?.path !== p.path;
  const top = $('page').scrollTop;
  state.page = p;
  document.title = `${p.title} – ${state.m.base.title}`;
  const text = el('div.text');
  // The program shows tags of a page as letters, so this HTML is all its own.
  text.innerHTML = p.html;
  for (const img of text.querySelectorAll('img')) img.src = `${img.getAttribute('src')}&base=${encodeURIComponent(state.m.base.name)}`;
  for (const a of text.querySelectorAll('a[href]')) {
    const to = target(a.getAttribute('href'));
    if (to?.page) a.href = goTo(to.page, to.slug ? `?to=${encodeURIComponent(to.slug)}` : '');
    else if (to?.file && p.files.some(f => f.path === to.file && f.inside)) Object.assign(a, { href: fileAt(p.files.find(f => f.path === to.file).inside), target: '_blank', rel: 'noreferrer' });
    else if (to?.file) {
      a.title = to.file;
      a.onclick = e => {
        e.preventDefault();
        navigator.clipboard?.writeText(to.file).then(() => say(L(`Outside the base, the path is copied: ${to.file}`, `Вне базы, путь скопирован: ${to.file}`)), () => say(to.file));
      };
    } else if (to?.url) Object.assign(a, { target: '_blank', rel: 'noreferrer' });
    else if (!a.getAttribute('href').startsWith('#')) a.onclick = e => {
      e.preventDefault();
      say(L('This link leads nowhere', 'Эта ссылка никуда не ведёт'));
    };
  }
  const near = (title, items, at) => (items.length ? [el('div.caption', {}, `${title} · ${items.length}`), ...items.map(x => row({ mark: dot(x.group), name: x.title, sub: x.words || x.path, press: read(x, at ? `?line=${x.line}` : '') }))] : []);
  const wide = $('page').classList.contains('wide');
  $('page').replaceChildren(
    el('header', {}, el('button.icon', { onclick: () => history.back(), title: L('Back', 'Назад'), 'aria-label': L('Back', 'Назад') }, draw(ICON.left)), el('span', { title: p.file }, p.path),
      el('button.icon', { 'aria-pressed': wide, title: L('Without the graph', 'Без графа'), 'aria-label': L('Without the graph', 'Без графа'), onclick: e => {
        const on = $('page').classList.toggle('wide');
        $('graph').hidden = on;
        e.currentTarget.setAttribute('aria-pressed', on);
      } }, draw(ICON.wide)),
      el('button.icon', { onclick: () => go(''), title: L('Close', 'Закрыть'), 'aria-label': L('Close', 'Закрыть') }, draw(ICON.x))),
    el('div.inner', {}, text, el('div.near', {}, near(L('Linked from', 'Ссылаются сюда'), p.in, true), near(L('Links to', 'Ведёт на'), p.out), p.files.some(f => f.inside) && el('div.caption', {}, L('Files', 'Файлы')), p.files.map(f => f.inside && state.m.fileAt.get(f.inside)).filter(Boolean).map(f => doc({ ...f, page: undefined })))));
  $('page').hidden = false;
  $('graph').hidden = wide;
  $('page').scrollTop = fresh ? 0 : top;
  if (slug) document.getElementById(slug)?.scrollIntoView();
  else if (line && fresh) mark(text);
  if (fresh) {
    for (const d of above(p.path)) state.open.add(d);
    list();
    $('list').querySelector('[aria-current]')?.scrollIntoView({ block: 'nearest' });
  }
  // The place for the graph has become smaller.
  requestAnimationFrame(() => graph.show(state.m.at.get(p.path)?.i ?? -1));
}
// The words of the search, lit where they stand; the line found goes first.
function mark(text) {
  const hit = state.found?.hits.find(h => h.path === state.page.path);
  if (!hit) return;
  const line = hit.parts.map(p => p[0]).join('').replace(/^… | …$/g, '').trim();
  const words = [...new Set(hit.parts.filter(p => p[1]).map(p => p[0].toLowerCase()))];
  if (!words.length) return;
  const walk = document.createTreeWalker(text, NodeFilter.SHOW_TEXT);
  const nodes = [];
  while (walk.nextNode()) nodes.push(walk.currentNode);
  let best = null;
  for (const n of nodes) {
    const low = n.data.toLowerCase();
    let at = -1;
    for (const w of words) {
      const i = low.indexOf(w);
      if (i >= 0 && (at < 0 || i < at)) at = i;
    }
    if (at < 0) continue;
    const block = n.parentElement.closest('p, li, td, h1, h2, h3, h4, pre') ?? n.parentElement;
    const m = el('mark', {}, n.data.slice(at, at + words.find(w => low.startsWith(w, at)).length));
    n.splitText(at).splitText(m.textContent.length);
    n.nextSibling.replaceWith(m);
    if (!best || block.textContent.includes(line.slice(0, 60)) && !best.sure) best = { m, sure: block.textContent.includes(line.slice(0, 60)) };
  }
  best?.m.scrollIntoView({ block: 'center' });
}
function close() {
  if (state.back) document.body.classList.remove('closed');
  state.back = false;
  state.reading = null;
  state.page = null;
  $('page').hidden = true;
  $('page').classList.remove('wide');
  $('graph').hidden = false;
  document.title = state.m?.base.title ?? 'wiki-kit';
  graph.show(-1);
  list();
}
function route() {
  if (!state.m) return;
  const [, path, query = ''] = location.hash.match(/^#\/page\/([^?]*)\??(.*)$/) ?? [];
  if (!path) return close();
  const q = new URLSearchParams(query);
  open(decodeURIComponent(path), { line: Number(q.get('line')) || null, slug: q.get('to') });
}

// --- What is asked of the program

let looking = false;
async function look() {
  if (looking) return;
  looking = true;
  try {
    const a = await ask('look', state.stamp ? { have: state.stamp } : {});
    if (a.same) return;
    const first = !state.m || state.m.base.path !== a.base?.path;
    Object.assign(state, { stamp: a.stamp ?? null, bases: a.bases, gone: a.gone ?? null, m: a.pages ? model(a) : null });
    $('base').replaceChildren(el('span', {}, state.m?.base.title ?? L('Knowledge base', 'База знаний')), draw(ICON.down));
    menu();
    tabs();
    if (!state.m) {
      list();
      return;
    }
    if (first) state.open = new Set();
    state.tree = tree(state.m.pages);
    $('foot').replaceChildren(el('span', {}, `${count(state.m.pages.length, 'page', ['страница', 'страницы', 'страниц'])} · ${count(state.m.edges.length / 2, 'link', ['связь', 'связи', 'связей'])}`), el('span.gap'), el('span', {}, `v${a.version}`));
    legend();
    list();
    const m = state.m;
    const look = `${m.base.path} ${m.shape} ${m.tint}`;
    if (state.look === look) graph.renew(m);
    else {
      const g = await ask('graph', { base: m.base.name });
      if (g.shape === m.shape) {
        state.look = look;
        graph.set(m, g);
      } else state.stamp = null;
    }
    if (first || state.page) route();
  } catch (e) {
    say(e.message);
  } finally {
    looking = false;
  }
}
const find = newest(async words => {
  const found = words && state.m ? await ask('search', { words, limit: 200, base: state.m.base.name }).catch(e => (say(e.message), null)) : null;
  if (!words !== !$('search').value.trim()) return;
  Object.assign(state, { found, pick: 0 });
  graph.found = found?.hits.map(h => h.path) ?? null;
  if (found) graph.chosen = -1;
  graph.draw();
  tabs();
  list();
  $('list').scrollTop = 0;
});
$('search').addEventListener('input', () => find($('search').value.trim()));
$('search').addEventListener('keydown', e => {
  const hits = state.found?.hits;
  if (e.key === 'Escape') {
    if (!$('search').value) $('search').blur();
    $('search').value = '';
    $('search').dispatchEvent(new Event('input'));
  } else if (hits?.length && (e.key === 'ArrowDown' || e.key === 'ArrowUp')) {
    state.pick = Math.max(0, Math.min(hits.length - 1, state.pick + (e.key === 'ArrowDown' ? 1 : -1)));
    list();
    $('list').querySelector('.on')?.scrollIntoView({ block: 'nearest' });
  } else if (hits?.length && e.key === 'Enter') read(hits[state.pick], `?line=${hits[state.pick].line}`)();
  else return;
  e.preventDefault();
  e.stopPropagation();
});
addEventListener('keydown', e => {
  if (e.target.matches('input')) return;
  if (e.key === '/' || e.key === 'f' && (e.metaKey || e.ctrlKey) && !state.page) {
    document.body.classList.remove('closed');
    $('search').focus();
    $('search').select();
    e.preventDefault();
  } else if (e.key === 'Escape' && state.page) go('');
});
addEventListener('hashchange', route);
night.addEventListener('change', () => state.m && (list(), legend()));
$('base').onclick = () => ($('bases').hidden = !$('bases').hidden);
$('hide').append(draw(ICON.side));
$('show').append(draw(ICON.side));
$('fit').append(draw(ICON.wide));
$('hide').onclick = $('show').onclick = () => document.body.classList.toggle('closed');
$('less').onclick = () => (graph.camera.zoom(0.7), graph.draw());
$('more').onclick = () => (graph.camera.zoom(1.4), graph.draw());
$('fit').onclick = () => state.m && graph.fit();
$('search').placeholder = L('Search the base', 'Поиск по базе');
for (const [id, name] of Object.entries({ hide: L('Hide the list', 'Скрыть список'), show: L('Show the list', 'Показать список'), less: L('Farther', 'Дальше'), more: L('Closer', 'Ближе'), fit: L('The whole graph', 'Весь граф'), search: L('Search the base', 'Поиск по базе'), map: L('The graph of links', 'Граф связей') })) {
  $(id).setAttribute('aria-label', name);
  if (id !== 'map' && id !== 'search') $(id).title = name;
}
look();
setInterval(() => document.visibilityState === 'visible' && look(), 3000);

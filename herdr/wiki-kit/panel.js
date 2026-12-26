// The tab: search, the folders of the base, what has changed lately, what is broken, and a page to read.
import { div } from 'gpui-kit';
import { h_flex, v_flex, Input, InputState, ScrollHandle, Scrollbar } from 'gpui-base';
import { checking, layout, nextCommand, pickFolder, run, theme, window } from 'herdr';
import { above, ago, recent, rows, tree } from './model.js';
import { bones, button, caption, dot, empty, FONT, icon, iconButton, row, tab } from './parts.js';
import { Reader } from './reader.js';
import { act, ask, browse, color, look, SELF, showGraph, store, turned, watch } from './store.js';
import { agoText, L, linksText, pagesText } from './words.js';

// How old what is on screen may be: agents write pages without a word.
const FRESH = 3000;
// Rows of a list drawn before the person asks for more.
const PAGE = 150;

const node = (id, n = layout()) => (n?.id === id ? n : (n?.children ?? []).map(c => node(id, c)).find(Boolean));
const shown = () => window()?.active !== false && window()?.visible !== false && !node('panel')?.hidden && node('panel-body')?.active === SELF;

export class Panel {
  constructor(cx) {
    this.cx = cx;
    this.list = ScrollHandle.new();
    Object.assign(this, { tab: 'pages', limit: PAGE, found: null, menu: false });
    this.open = new Set();
    this.search = InputState.new({ placeholder: L('Search the base', 'Поиск по базе') });
    this.search.on('change', () => this.find());
    this.reader = new Reader(cx, { graph: path => showGraph(path) });
    if (checking()) return;
    cx.spawn(() => look());
    cx.timer.every(500, () => {
      if (shown() && Date.now() - store.asked > FRESH) look();
    });
    cx.spawn(async cx => {
      for (;;) {
        const c = await nextCommand();
        if (c === 'close') run('layout.hide', { id: 'panel' });
        if (c === 'find') {
          this.reader.close();
          this.search.focus();
          cx.notify();
        }
      }
    });
  }
  top() {
    this.limit = PAGE;
    this.list.scroll_to_item(0);
  }
  // Asked after a short rest of the fingers; an answer to earlier words is dropped.
  find() {
    const words = this.search.value().trim();
    const mine = (this.asking = {});
    if (!words) {
      this.found = null;
      this.cx.notify();
      return;
    }
    this.cx.spawn(async cx => {
      await cx.sleep(90);
      if (this.asking !== mine) return;
      try {
        const a = await ask('search', { words, limit: 60, base: store.m?.base.name });
        if (this.asking !== mine) return;
        this.found = a;
        this.top();
      } catch (e) {
        if (this.asking !== mine) return;
        this.found = { error: e.message };
      }
      cx.notify();
    });
  }

  draw() {
    watch();
    const t = theme();
    const { m } = store;
    if (m && this.of !== m) {
      // Another base has other folders; the same one keeps what is open.
      if (this.root !== m.base.path) {
        this.open = new Set();
        if (this.root) this.reader.close();
      }
      Object.assign(this, { of: m, root: m.base.path, tree: tree(m.pages), late: recent(m.pages, 60) });
      if (this.found) this.find();
    }
    const el = v_flex().id('wk').size_full().min_h(0).text_size(13).text_color(t.foreground).font_family(FONT()).key_context('WikiKit').on_key_down((e, cx) => {
      if (e.key !== 'escape') return;
      if (this.menu) this.menu = false;
      else if (this.reader.at) this.reader.back();
      else if (this.search.value()) this.search.set_value('');
      else return;
      cx.stop_propagation();
      cx.notify();
    });
    if (m && this.reader.at) return el.child(this.reader.draw(t));
    return el.child(this.head(t, m)).children(this.menu ? [this.bases(t)] : []).children(m ? [this.field(t), this.found ? div().h(1).flex_none().bg(t.border) : this.tabs(t, m)] : []).child(this.body(t, m)).children(m ? [this.foot(t, m)] : []);
  }
  head(t, m) {
    const many = store.bases.length > 0;
    return h_flex().h(44).flex_none().pl(10).pr(8).gap(2).items_center()
      .child(h_flex().id('wk-base').h(28).px(6).gap(8).min_w(0).items_center().rounded(6).when(many, x => x.cursor_pointer().hover(s => s.bg(t.hover)).on_click((_e, cx) => {
        this.menu = !this.menu;
        cx.notify();
      })).child(icon('book', 16)).child(div().min_w(0).truncate().text_size(14).font_semibold().child(m?.base.title ?? L('Knowledge base', 'База знаний'))).children(many ? [icon('chevron-down', 12, t.dim)] : []))
      .child(div().flex_1())
      .children(m ? [iconButton(t, 'wk-graph', 'graph', L('The graph of links', 'Граф связей'), () => showGraph(), { size: 16 }), iconButton(t, 'wk-browser', 'globe', L('Open in the browser', 'Открыть в браузере'), () => browse())] : []);
  }
  connect() {
    this.menu = false;
    this.cx.spawn(async () => {
      const path = await pickFolder({ prompt: L('Connect', 'Подключить') });
      if (path) await act('add', { path });
    });
  }
  bases(t) {
    return v_flex().flex_none().py(4).border_b(1).border_t(1).border_color(t.border).children(store.bases.map((b, i) => row(t, `wk-b-${i}`, {
      mark: b.current ? icon('check', 14) : div().size(14).flex_none(), name: b.name, sub: b.gone ? L(`${b.short} – the folder is gone`, `${b.short} – папки нет`) : b.short,
      side: iconButton(t, `wk-b-x-${i}`, 'x', L('Take off the list, the files stay', 'Убрать из списка, файлы останутся'), () => act('drop', { name: b.name }), { size: 12 }),
      press: () => {
        this.menu = false;
        if (!b.current) act('use', { name: b.name });
      },
    }))).child(row(t, 'wk-b-add', { mark: icon('plus', 14, t.muted), name: L('Connect a folder…', 'Подключить папку…'), press: () => this.connect() }));
  }
  field(t) {
    return h_flex().flex_none().h(32).mx(12).mb(6).px(9).gap(7).items_center().rounded(8).border_1().border_color(t.input)
      .child(icon('search', 14, t.dim)).child(div().flex_1().min_w(0).child(Input.new(this.search)))
      .children(this.search.value() ? [iconButton(t, 'wk-clear', 'x', L('Clear', 'Очистить'), () => this.search.set_value(''), { size: 12 })] : []);
  }
  tabs(t, m) {
    const go = id => () => {
      this.tab = id;
      this.top();
    };
    const bad = m.broken.length + (m.index ? 1 : 0);
    return h_flex().h(37).flex_none().px(16).gap(16).items_end().border_b(1).border_color(t.border)
      .child(tab(t, 'wk-pages', L('Pages', 'Страницы'), this.tab === 'pages', go('pages')))
      .child(tab(t, 'wk-late', L('Recent', 'Недавние'), this.tab === 'late', go('late')))
      .child(tab(t, 'wk-check', L('Check', 'Проверка'), this.tab === 'check', go('check'), bad));
  }
  foot(t, m) {
    return h_flex().id('wk-foot').h(34).flex_none().px(16).gap(8).items_center().border_t(1).border_color(t.border).text_size(12).text_color(t.muted).tooltip(m.base.path)
      .child(div().flex_1().min_w(0).truncate().child(`${pagesText(m.pages.length)} · ${linksText(m.edges.length / 2)}`)).child(div().flex_none().text_color(t.dim).child(`v${store.version}`));
  }
  body(t, m) {
    let items;
    if (store.error && !m) items = [empty(t, store.error)];
    else if (store.gone) items = [empty(t, L(`The folder of the base “${store.gone}” is gone. Choose another base above.`, `Папки базы «${store.gone}» больше нет. Выбери другую базу выше.`))];
    else if (store.none) items = [empty(t, L('Connect a folder with Markdown files. A vault of Obsidian fits as it is; nothing in the folder changes.', 'Подключи папку с файлами Markdown. Хранилище Obsidian подойдёт как есть, в папке ничего не изменится.')), h_flex().px(16).child(button(t, 'wk-add', L('Choose a folder', 'Выбрать папку'), () => this.connect(), { main: true }))];
    else if (!m) items = [div().h(8), bones(t, 8)];
    else if (this.found) items = this.hits(t);
    else items = { pages: () => this.pages(t), late: () => this.recent(t), check: () => this.check(t, m) }[this.tab]();
    return div().flex_1().min_h(0).relative()
      .child(v_flex().id(`wk-body-${this.tab}`).absolute().inset_0().overflow_y_scroll().track_scroll(this.list).pt(4).pb(12).children(items.map(x => div().w_full().flex_none().child(x))))
      .child(Scrollbar.vertical(`wk-body-${this.tab}`).absolute().inset_0());
  }
  read(p, at = {}) {
    this.reader.open({ path: p.path, ...at });
  }
  most(t, list, draw) {
    return [...list.slice(0, this.limit).map(draw), ...(list.length > this.limit ? [row(t, 'wk-list-more', { name: L(`Show ${list.length - this.limit} more`, `Показать ещё ${list.length - this.limit}`), press: () => (this.limit += PAGE * 2) })] : [])];
  }
  pages(t) {
    return this.most(t, rows(this.tree, this.open), x => {
      const pad = 10 + x.depth * 14;
      const line = h_flex().h(28).mx(6).pl(pad).pr(10).gap(7).items_center().rounded(6).cursor_pointer().hover(s => s.bg(t.hover));
      if (x.dir) return line.id(`wk-d-${x.dir.path}`).on_click((_e, cx) => {
        if (x.open) this.open.delete(x.dir.path);
        else this.open.add(x.dir.path);
        cx.notify();
      }).child(icon(x.open ? 'chevron-down' : 'chevron-right', 12, t.dim)).child(icon('folder', 14, t.muted)).child(div().flex_1().min_w(0).truncate().child(x.dir.name)).child(div().flex_none().text_size(12).text_color(t.dim).child(String(x.dir.count)));
      return line.id(`wk-p-${x.page.path}`).tooltip(x.page.path).on_click((_e, cx) => {
        this.read(x.page);
        cx.notify();
      }).child(h_flex().w(12).flex_none().justify_center().child(dot(color(t, x.page.group), 7))).child(div().flex_1().min_w(0).truncate().when(x.page.aside, d => d.text_color(t.muted)).child(x.page.title));
    });
  }
  recent(t) {
    const now = Date.now();
    return this.late.map(p => row(t, `wk-l-${p.i}`, { mark: dot(color(t, p.group)), name: p.title, sub: p.path, side: div().flex_none().text_size(12).text_color(t.dim).child(agoText(ago(p.changed, now))), press: () => this.read(p) }));
  }
  hits(t) {
    const { found } = this;
    if (found.error) return [empty(t, found.error)];
    if (!found.hits.length) return [empty(t, L('Nothing found. Fewer words or another form may help.', 'Ничего не нашлось. Попробуй меньше слов или другие.'))];
    return [caption(t, L(`Found: ${found.total}`, `Нашлось: ${found.total}`)), ...found.hits.map((h, i) =>
      v_flex().id(`wk-h-${i}`).mx(6).px(10).py(8).gap(3).rounded(8).cursor_pointer().hover(s => s.bg(t.hover)).on_click((_e, cx) => {
        this.read(h, { line: h.line });
        cx.notify();
      })
        .child(h_flex().w_full().gap(8).items_center().child(dot(color(t, h.group))).child(div().flex_1().min_w(0).truncate().font_medium().child(h.title)).children(h.aside ? [icon('archive', 12, t.dim)] : []))
        .children(h.heading && h.heading !== h.title ? [div().w_full().truncate().text_size(12).text_color(t.muted).child(h.heading)] : [])
        .child(this.words(t, h.parts)))];
  }
  // The line with the found words: broken into words, so it wraps like a text.
  words(t, parts) {
    const all = parts.flatMap(([text, on]) => (text.match(/\S+\s*|\s+/g) ?? []).map(w => [w, on])).slice(0, 60);
    return h_flex().w_full().flex_wrap().max_h(54).overflow_hidden().text_size(12.5).line_height('18px').text_color(t.muted).children(all.map(([w, on]) => {
      const el = div().flex_none().max_w_full().whitespace_nowrap().pr(/\s$/.test(w) ? 3.4 : 0).child(w.trimEnd());
      return on ? el.text_color(t.foreground).font_semibold() : el;
    }));
  }
  check(t, m) {
    const page = i => m.pages[i];
    const out = [];
    if (m.index) out.push(caption(t, L('Table of contents', 'Оглавление')), empty(t, L(`${m.index} is out of date. An agent writes it anew with: wiki-kit index`, `${m.index} устарело. Агент соберёт его командой wiki-kit index`)));
    if (m.broken.length) out.push(caption(t, `${L('Broken links', 'Битые ссылки')} · ${m.broken.length}`), ...this.most(t, m.broken, ([i, line, to, heading], n) => row(t, `wk-bad-${n}`, { mark: dot(t.ansi1), name: to, sub: `${page(i).path}:${line}${heading ? L(' · no such heading', ' · нет такого заголовка') : ''}`, press: () => this.read(page(i), { line }) })));
    if (m.old.length) out.push(caption(t, `${L('Not checked for long', 'Давно не проверяли')} · ${m.old.length}`), ...m.old.map(([i, days]) => row(t, `wk-old-${i}`, { mark: dot(t.working), name: page(i).title, sub: L(`${days} days ago`, `${days} дн. назад`), press: () => this.read(page(i)) })));
    if (m.alone.length) out.push(caption(t, `${L('Pages without links', 'Страницы без связей')} · ${m.alone.length}`), ...m.alone.slice(0, 100).map(i => row(t, `wk-alone-${i}`, { mark: dot(color(t, page(i).group)), name: page(i).title, sub: page(i).path, press: () => this.read(page(i)) })));
    if (m.review) out.push(caption(t, L('The whole base', 'Вся база')), empty(t, L(`Gone through ${m.review} days ago. Ask an agent: “check the knowledge base”.`, `Просматривали ${m.review} дн. назад. Попроси агента: «проверь базу знаний».`)));
    return out.length ? out : [h_flex().px(16).py(14).gap(9).items_center().child(icon('circle-check', 16, t.ansi2)).child(L('All links lead somewhere', 'Все ссылки на месте'))];
  }
}
export { turned };

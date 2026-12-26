// One page to read, with the way back: its text, who links to it and where it leads. The tab and the window with the graph draw the same one.
import { div } from 'gpui-kit';
import { h_flex, v_flex, Scrollbar, ScrollHandle, TextView } from 'gpui-base';
import { lineAt, target } from './model.js';
import { caption, dot, empty, icon, iconButton, row, spinner } from './parts.js';
import { ask, browse, color, openFile, outside, store, tell, turned } from './store.js';
import { L, linksText } from './words.js';

// Parts of a page drawn before the person asks for more, and links in one list.
const PARTS = 40;
const LINKS = 60;

export class Reader {
  // seen(path): the page on screen has become another. graph: shows a page on the graph.
  constructor(cx, { seen, graph }) {
    Object.assign(this, { cx, seen, graph, page: null, trail: [], limit: PARTS });
    this.scroll = ScrollHandle.new();
  }
  get path() {
    return this.at?.path ?? null;
  }
  // at: { path, slug, line }. The way back leads through the pages read before.
  open(at, back = true) {
    if (this.at && back && this.at.path !== at.path) this.trail.push(this.at);
    this.at = at;
    this.error = null;
    this.seen?.(at.path);
    if (this.page?.path === at.path && this.stamp === store.stamp) this.reach();
    else this.load(true);
  }
  back() {
    const at = this.trail.pop();
    if (at) this.open(at, false);
    else this.close();
  }
  close() {
    Object.assign(this, { at: null, page: null, trail: [] });
    this.seen?.(null);
  }
  load(fresh) {
    const { at } = this;
    this.stamp = store.stamp;
    this.slow = false;
    if (!this.page) this.cx.timer.after(250, () => {
      if (this.page || this.at !== at) return;
      this.slow = true;
      this.cx.notify();
    });
    this.cx.spawn(async () => {
      try {
        const kept = store.pages;
        const page = kept.get(at.path) ?? await ask('page', { path: at.path, base: store.m.base.name });
        if (kept.size > 50) kept.clear();
        if (this.stamp === store.stamp) kept.set(at.path, page);
        if (this.at !== at) return;
        this.page = page;
        if (fresh) {
          this.limit = PARTS;
          this.scroll.scroll_to_item(0);
          this.reach();
        }
      } catch (e) {
        if (this.at !== at) return;
        this.error = e.message;
      }
      // Not the task's own: it may have begun in the view of the map.
      this.cx.notify();
    });
  }
  // The heading or the line that was asked for comes into view. The head of the page is the first thing in the list.
  reach() {
    const { slug, line } = this.at;
    const { parts } = this.page;
    let n = -1;
    if (line) n = parts.findLastIndex(p => p.line <= line);
    else if (slug) n = parts.findIndex(p => p.slug === slug || p.slug === slug.toLowerCase());
    if (n < 0) return;
    this.limit = Math.max(this.limit, n + 5);
    this.cx.timer.after(60, () => this.scroll.scroll_to_item(parts.length > n + 1 ? Math.min(n + 2, parts.length) : n + 1));
    this.cx.timer.after(90, () => this.scroll.scroll_to_item(n + 1));
  }
  follow(address, cx) {
    const to = target(address);
    if (!to) return;
    if (to.page) this.open({ path: to.page, slug: to.slug });
    else if (to.file) openFile(to.file);
    else outside(to.url);
    cx.notify();
  }
  neighbours(t, id, title, list) {
    if (!list.length) return [];
    return [caption(t, `${title} · ${list.length}`), ...list.slice(0, LINKS).map((x, i) => row(t, `wk-${id}-${i}`, { mark: dot(color(t, x.group)), name: x.title, sub: x.words || x.path, press: () => this.open({ path: x.path, line: id === 'in' ? x.line : null }) }))];
  }
  // close: takes the graph over the whole window away. shut: the page stands beside the graph and can be put away.
  draw(t, { close = null, shut = false } = {}) {
    if (this.stamp !== store.stamp && this.at && store.m) this.load(false);
    const p = this.page;
    const head = h_flex().h(44).flex_none().pl(8).pr(8).gap(2).items_center().border_b(1).border_color(t.border)
      .child(iconButton(t, 'wk-back', 'chevron-left', L('Back', 'Назад'), () => this.back(), { size: 15 }))
      .child(div().id('wk-path').flex_1().min_w(0).truncate().text_size(12.5).text_color(t.muted).tooltip(p?.file ?? '').child(this.at.path))
      .children(p ? [
        ...(this.graph && !p.aside ? [iconButton(t, 'wk-on-graph', 'graph', L('Show on the graph', 'Показать на графе'), () => this.graph(p.path))] : []),
        iconButton(t, 'wk-file', 'file-text', L('Open in Files', 'Открыть в файлах'), () => {
          openFile(p.file);
          close?.();
        }),
        iconButton(t, 'wk-tell', 'square-pen', L('Give to the chat', 'Передать в чат'), () => {
          tell(`${p.file} `);
          close?.();
        }),
        iconButton(t, 'wk-web', 'globe', L('Open in the browser', 'Открыть в браузере'), () => browse(p.path)),
      ] : [])
      .children(shut ? [iconButton(t, 'wk-close', 'x', L('Close the page', 'Закрыть страницу'), () => this.close())] : []);
    let body;
    if (this.error) body = [empty(t, this.error)];
    // A page comes in a moment; a sign of waiting would only flash.
    else if (!p) body = this.slow ? [h_flex().p(20).child(spinner(16))] : [];
    else {
      const shown = p.parts.slice(0, this.limit);
      const { line } = this.at;
      const asked = line ? p.parts.findLastIndex(x => x.line <= line) : -1;
      body = [
        h_flex().px(20).pt(16).pb(2).gap(8).items_center().text_size(12).text_color(t.muted).child(dot(color(t, p.group))).child(linksText(store.m.at.get(p.path)?.links ?? 0)).children(p.aside ? [icon('archive', 12), L('archive', 'архив')] : []),
        ...shown.map((x, i) => {
          let el = TextView.markdown(`wk-text-${p.path}-${i}`, x.text).raw_html(false).selectable(true).on_link_click((url, cx) => this.follow(url, cx)).w_full().text_size(14).line_height('22px');
          const mark = i === asked ? lineAt(x.text, line - x.line + 1) : null;
          if (mark && mark[1] > mark[0]) el = el.highlight_range(mark[0], mark[1], t.selection);
          return div().px(20).py(4).child(el);
        }),
        ...(p.parts.length > shown.length ? [row(t, 'wk-more', { name: L(`Show ${p.parts.length - shown.length} more`, `Показать ещё ${p.parts.length - shown.length}`), press: () => (this.limit += PARTS * 2) })] : []),
        ...(p.broken.length ? [caption(t, L('Broken links', 'Битые ссылки')), ...p.broken.map(([n, to], i) => row(t, `wk-bad-${i}`, { name: to, sub: L(`line ${n}`, `строка ${n}`), press: () => this.open({ path: p.path, line: n }) }))] : []),
        div().h(10),
        ...this.neighbours(t, 'in', L('Linked from', 'Ссылаются сюда'), p.in),
        ...this.neighbours(t, 'out', L('Links to', 'Ведёт на'), p.out),
        ...(p.files.length ? [caption(t, `${L('Files', 'Файлы')} · ${p.files.length}`), ...p.files.slice(0, LINKS).map((f, i) => row(t, `wk-f-${i}`, { mark: icon('file-text', 13, t.dim), name: f.words, sub: f.short, press: () => { openFile(f.path); close?.(); } }))] : []),
      ];
    }
    return v_flex().size_full().min_h(0).child(head).child(div().flex_1().min_h(0).relative()
      .child(v_flex().id('wk-page').absolute().inset_0().overflow_y_scroll().track_scroll(this.scroll).pb(24).children(body.map(x => div().w_full().flex_none().child(x))))
      .child(Scrollbar.vertical('wk-page').absolute().inset_0()));
  }
}
export { turned };

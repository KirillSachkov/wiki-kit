// The graph with the page that was pressed beside it: in the tab, and over the whole window when it is asked for (props.role).
import { div } from 'gpui-kit';
import { h_flex, v_flex, Input, InputState } from 'gpui-base';
import { checking, closeOverlay, theme } from 'herdr';
import { Map_ } from './map.js';
import { dot, empty, FONT, icon, iconButton, pressed, spinner, still, zoom } from './parts.js';
import { Reader } from './reader.js';
import { newest } from './model.js';
import { ask, browse, color, look, placeAll, placed, showGraph, store, turned, watch } from './store.js';
import { L, linksText, pagesText } from './words.js';

// From this width on the page stands to the right of the map, in a narrower place under it.
const WIDE = 760;

export class Graph {
  // over: the overlay it fills. leave: what the way back does in the tab.
  constructor(cx, { over = null, page = null, leave = null }) {
    Object.assign(this, { cx, over, leave, width: 0, folders: Boolean(over) });
    this.handle = cx.focus_handle();
    this.map = new Map_(cx, i => {
      if (i < 0) this.reader.close();
      else this.reader.open({ path: store.m.pages[i].path });
      this.cx.notify();
    });
    this.reader = new Reader(cx, { seen: path => {
      const at = path === null ? -1 : store.m.at.get(path)?.i ?? -1;
      // A page reached by a link may be off the screen.
      if (at !== this.map.chosen && at >= 0) this.map.show(at);
      else this.map.choose(at);
    } });
    this.search = InputState.new({ placeholder: L('Find on the graph', 'Найти на графе') });
    this.finds = newest(words => this.find(words));
    this.search.on('change', () => this.finds(this.search.value().trim()));
    this.search.on('submit', () => {
      const first = this.map.found?.[0];
      if (first) this.reader.open({ path: first });
    });
    if (checking()) return;
    // The cx of init speaks for whoever is heard now, and a press on the map is heard by the view of the map. The one of a task is always the window's.
    cx.spawn(own => {
      this.cx = this.reader.cx = this.map.cx = own;
    });
    if (over) this.show(page);
  }
  // On screen from now on. What the tab knows is shown at once, news come after it.
  show(page = null) {
    this.handle.focus();
    if (page && this.map.made) this.reader.open({ path: page });
    else if (page) {
      this.map.want = page;
      if (store.m?.at.has(page)) this.reader.open({ path: page });
    }
    this.cx.spawn(async cx => {
      try {
        if (!placed()) await placeAll();
        await look();
        await placeAll();
      } catch (e) {
        this.error = e.message;
      }
      cx.notify();
    });
  }
  close() {
    if (this.leave) return this.leave();
    // The tab goes on with the page that was read here. Its views answer only to itself, so it takes the page on its own.
    store.left = { path: this.reader.path };
    turned();
    closeOverlay(this.over);
  }
  follow(path) {
    if (path === this.reader.path) return;
    if (path) this.reader.open({ path });
    else this.reader.close();
    this.cx.notify();
  }
  async find(words) {
    const a = words ? await ask('search', { words, limit: 300, aside: false, base: store.m.base.name }).catch(() => null) : null;
    if (words && !a || words !== this.search.value().trim()) return;
    this.map.find(a?.hits.map(h => h.path) ?? null);
    this.cx.notify();
  }
  draw(cx) {
    watch();
    const t = theme();
    const { m } = store;
    if (m && !placed() && store.graph && !this.placing) {
      this.placing = true;
      cx.spawn(async () => {
        await placeAll().catch(() => {});
        this.placing = false;
      });
    }
    this.map.ready();
    if (store.left && !this.over) {
      const { path } = store.left;
      store.left = null;
      cx.spawn(async cx => {
        // Not from within a drawing.
        await cx.sleep(0);
        this.follow(path);
      });
    }
    const wide = this.width >= WIDE;
    const page = m && this.reader.at;
    return v_flex().id('wk-window').track_focus(this.handle).key_context('WikiKitWindow').size_full().min_h(0).text_size(13).text_color(t.foreground).font_family(FONT()).when(Boolean(this.over), x => x.rounded(12).overflow_hidden().border_1().border_color(t.input).bg(t.popover))
      .on_size_change((s, cx) => {
        this.width = s.width / zoom();
        cx.notify();
      })
      .on_key_down((e, cx) => {
        if (e.key === 'escape') {
          if (this.search.value()) {
            this.search.set_value('');
            this.finds('');
          } else if (this.reader.at) this.reader.close();
          else this.close();
        } else if (e.key === 'f' && (e.modifiers?.platform || e.modifiers?.control)) this.search.focus();
        else return;
        cx.stop_propagation();
        cx.notify();
      })
      .children(this.over ? [this.head(t, m)] : [this.bar(t), this.field(t)])
      .child((wide ? h_flex().items_stretch() : v_flex()).flex_1().w_full().min_h(0)
        .child(div().flex_1().min_w(0).min_h(0).when(!wide, x => x.w_full()).relative().bg(t.background).child(this.error ? empty(t, this.error) : this.map.view).children(m && this.map.made ? [this.legend(t, m)] : [div().absolute().left(20).top(20).child(spinner(18))]))
        .children(page ? [(wide ? div().w(440).flex_none().border_l(1) : div().w_full().h('55%').flex_none().border_t(1)).min_h(0).border_color(t.border).child(this.reader.draw(t, { shut: true, close: this.over ? () => this.close() : null }))] : []));
  }
  tools(t, web) {
    return [
      iconButton(t, 'wk-w-less', 'minus', L('Farther', 'Дальше'), () => this.map.zoom(0.7)),
      iconButton(t, 'wk-w-more', 'plus', L('Closer', 'Ближе'), () => this.map.zoom(1.4)),
      iconButton(t, 'wk-w-fit', 'square', L('The whole graph', 'Весь граф'), () => this.map.fit()),
      ...(web ? [iconButton(t, 'wk-w-web', 'globe', L('Open in the browser', 'Открыть в браузере'), () => browse())] : []),
    ];
  }
  words(t) {
    const { found } = this.map;
    return [icon('search', 14, t.dim), div().flex_1().min_w(0).child(Input.new(this.search)), ...(found ? [div().flex_none().text_size(12).text_color(t.dim).child(String(found.length))] : [])];
  }
  // The same in the tab.
  bar(t) {
    return h_flex().h(44).flex_none().px(8).gap(2).items_center()
      .child(iconButton(t, 'wk-w-back', 'chevron-left', L('Back to the pages', 'К страницам'), () => this.close(), { size: 15 }))
      .child(div().flex_1().min_w(0).truncate().text_size(14).font_semibold().child(L('Graph of links', 'Граф связей')))
      .children(this.tools(t, false))
      .child(iconButton(t, 'wk-w-over', 'expand', L('Over the whole window', 'На весь экран'), () => showGraph(this.reader.path)));
  }
  field(t) {
    return h_flex().flex_none().h(32).mx(12).mb(8).px(9).gap(7).items_center().rounded(8).border_1().border_color(t.input).children(this.words(t));
  }
  head(t, m) {
    return h_flex().h(50).flex_none().pl(16).pr(10).gap(8).items_center().border_b(1).border_color(t.border)
      .child(icon('graph', 17)).child(div().flex_none().text_size(15).font_semibold().child(m?.base.title ?? L('Knowledge base', 'База знаний')))
      .children(m ? [div().flex_none().text_size(12.5).text_color(t.muted).child(`${pagesText(m.drawn.pages)} · ${linksText(m.drawn.links)}`)] : [])
      .child(div().flex_1())
      .child(h_flex().w(280).h(30).px(9).gap(7).items_center().rounded(8).border_1().border_color(t.input).children(this.words(t)))
      .children(this.tools(t, true))
      .child(iconButton(t, 'wk-w-x', 'x', L('Close', 'Закрыть'), () => this.close()));
  }
  // What a colour means; a press takes its pages off the graph and back.
  legend(t, m) {
    const chip = (id, on, press, ...parts) => still(h_flex().id(id).h(24).px(8).gap(6).items_center().rounded(6).cursor_pointer().text_size(12)).text_color(on ? t.foreground : t.dim).hover(s => s.bg(t.hover)).when(!on, x => x.opacity(0.6)).on_click(pressed(press)).children(parts);
    const { off } = this.map;
    const some = m.groups.map((g, i) => ({ ...g, i })).filter(g => g.count);
    // In the tab it would hide half of the map, so there it is folded at first.
    const name = h_flex().gap(6).items_center().child(L('Folders', 'Папки')).child(icon(this.folders ? 'chevron-down' : 'chevron-right', 11, t.dim));
    const fold = this.over ? [] : [chip('wk-folders', true, () => (this.folders = !this.folders), name)];
    return v_flex().absolute().left(10).bottom(10).p(4).rounded(9).bg(t.popover).border_1().border_color(t.border).max_h(360).id('wk-legend').overflow_y_scroll().children(fold)
      .children((this.folders ? some : []).map(g => chip(`wk-g-${g.i}`, !off.has(g.i), () => {
        if (off.has(g.i)) off.delete(g.i);
        else off.add(g.i);
      }, dot(color(t, g.i)), div().child(g.name || (some.length > 1 ? L('others', 'остальное') : L('pages', 'страницы'))), div().text_color(t.dim).child(String(g.count)))));
  }
}

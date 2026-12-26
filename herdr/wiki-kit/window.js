// The window with the graph: the map on the left, the page that was pressed on the right.
import { div } from 'gpui-kit';
import { h_flex, v_flex, Input, InputState } from 'gpui-base';
import { checking, closeOverlay, theme } from 'herdr';
import { Map_ } from './map.js';
import { dot, empty, FONT, icon, iconButton, pressed, spinner, still } from './parts.js';
import { Reader } from './reader.js';
import { newest } from './model.js';
import { ask, browse, color, look, placeAll, placed, store, watch } from './store.js';
import { L, linksText, pagesText } from './words.js';

export class Window {
  constructor(p, cx) {
    this.p = p;
    this.cx = cx;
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
    this.handle.focus();
    // The cx of init speaks for whoever is heard now, and a press on the map is heard by the view of the map. The one of a task is always the window's.
    cx.spawn(own => {
      this.cx = this.reader.cx = this.map.cx = own;
    });
    // What the tab knows is shown at once, news come after it.
    this.map.want = p.page;
    if (p.page && store.m?.at.has(p.page)) this.reader.open({ path: p.page });
    cx.spawn(async cx => {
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
    closeOverlay(this.p.overlay);
  }
  async find(words) {
    const a = words ? await ask('search', { words, limit: 300, base: store.m.base.name }).catch(() => null) : null;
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
    return v_flex().id('wk-window').track_focus(this.handle).key_context('WikiKitWindow').size_full().min_h(0).rounded(12).overflow_hidden().border_1().border_color(t.input).bg(t.popover).text_size(13).text_color(t.foreground).font_family(FONT())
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
      .child(this.head(t, m))
      .child(h_flex().flex_1().min_h(0).items_stretch()
        .child(div().flex_1().min_w(0).relative().bg(t.background).child(this.error ? empty(t, this.error) : this.map.view).children(m && this.map.made ? [this.legend(t, m)] : [div().absolute().left(20).top(20).child(spinner(18))]))
        .children(m && this.reader.at ? [div().w(440).flex_none().min_h(0).border_l(1).border_color(t.border).child(this.reader.draw(t, { close: () => this.close() }))] : []));
  }
  head(t, m) {
    const found = this.map.found;
    return h_flex().h(50).flex_none().pl(16).pr(10).gap(8).items_center().border_b(1).border_color(t.border)
      .child(icon('graph', 17)).child(div().flex_none().text_size(15).font_semibold().child(m?.base.title ?? L('Knowledge base', 'База знаний')))
      .children(m ? [div().flex_none().text_size(12.5).text_color(t.muted).child(`${pagesText(m.pages.length)} · ${linksText(m.edges.length / 2)}`)] : [])
      .child(div().flex_1())
      .child(h_flex().w(280).h(30).px(9).gap(7).items_center().rounded(8).border_1().border_color(t.input).child(icon('search', 14, t.dim)).child(div().flex_1().min_w(0).child(Input.new(this.search))).children(found ? [div().flex_none().text_size(12).text_color(t.dim).child(String(found.length))] : []))
      .child(iconButton(t, 'wk-w-less', 'minus', L('Farther', 'Дальше'), () => this.map.zoom(0.7)))
      .child(iconButton(t, 'wk-w-more', 'plus', L('Closer', 'Ближе'), () => this.map.zoom(1.4)))
      .child(iconButton(t, 'wk-w-fit', 'square', L('The whole graph', 'Весь граф'), () => this.map.fit()))
      .child(iconButton(t, 'wk-w-web', 'globe', L('Open in the browser', 'Открыть в браузере'), () => browse()))
      .child(iconButton(t, 'wk-w-x', 'x', L('Close', 'Закрыть'), () => this.close()));
  }
  // What a colour means; a press takes its pages off the graph and back.
  legend(t, m) {
    const chip = (id, on, press, ...parts) => still(h_flex().id(id).h(24).px(8).gap(6).items_center().rounded(6).cursor_pointer().text_size(12)).text_color(on ? t.foreground : t.dim).hover(s => s.bg(t.hover)).when(!on, x => x.opacity(0.6)).on_click(pressed(press)).children(parts);
    const { off } = this.map;
    const some = m.groups.map((g, i) => ({ ...g, i })).filter(g => g.count);
    return v_flex().absolute().left(10).bottom(10).p(4).rounded(9).bg(t.popover).border_1().border_color(t.border).max_h(360).id('wk-legend').overflow_y_scroll()
      .children(some.map(g => chip(`wk-g-${g.i}`, !off.has(g.i), () => {
        if (off.has(g.i)) off.delete(g.i);
        else off.add(g.i);
      }, dot(color(t, g.i)), div().child(g.name || (some.length > 1 ? L('others', 'остальное') : L('pages', 'страницы'))), div().text_color(t.dim).child(String(g.count)))))
      .children(m.pages.some(p => p.aside) ? [div().h(1).my(3).bg(t.border), chip('wk-g-aside', this.map.aside, () => (this.map.aside = !this.map.aside), icon('archive', 12), div().child(L('Archive', 'Архив')))] : []);
  }
}

// The graph drawn by Herdr: links and dots of a colour are paths in shares of one box. Moving and zooming only move and stretch the box,
// so they cost no work here. A path costs a call for each point, and Herdr stops a drawing that takes long: paths are built beforehand, a piece at a time.
import { div, PathBuilder } from 'gpui-kit';
import { bounds, Camera, hit, names, points, visible } from './model.js';
import { inside, zoom } from './parts.js';
import { color, store } from './store.js';

const round = n => Array.from({ length: n }, (_, i) => [Math.cos((i * Math.PI * 2) / n), Math.sin((i * Math.PI * 2) / n)]);
// Nobody sees the corners of a small dot.
const [SMALL, LARGE] = [round(12), round(28)];
// Links and dots in one piece: some two milliseconds.
const [LINKS, DOTS] = [400, 100];
const share = (v, from, all) => `${Math.round(((v - from) / all) * 1e6) / 1e4}%`;

export class Map_ {
  // pick(i | -1): a page was pressed, or the empty place beside them. found: paths, because numbers change with the base.
  constructor(cx, pick) {
    Object.assign(this, { cx, pick, camera: new Camera(), over: -1, chosen: -1, found: null, off: new Set(), aside: true, made: null, drag: null, fitted: false });
  }
  // What is on screen now. Other pages or other switches are built aside, and the old picture stays until the new one is whole.
  ready() {
    const { m, graph } = store;
    if (!m || this.made && this.made.m.base.path !== m.base.path) this.made = null;
    if (!m || graph?.of !== m) return this.made;
    const key = `${[...this.off].join()}/${this.aside}`;
    if ((this.made?.m !== m || this.made.key !== key) && (this.making?.m !== m || this.making.key !== key)) {
      this.making = { m, key };
      this.cx.spawn(cx => this.make(cx, this.making, graph));
    }
    return this.made;
  }
  async make(cx, job, graph) {
    await cx.sleep(1);
    const { m } = job;
    const list = points(graph);
    const box = bounds(list);
    const on = visible(m, { off: this.off, aside: this.aside });
    const order = list.map((_, i) => i).sort((a, b) => list[b].r - list[a].r);
    const pairs = [];
    for (let n = 0; n < m.edges.length; n += 2) if (on[m.edges[n]] && on[m.edges[n + 1]]) pairs.push([m.edges[n], m.edges[n + 1]]);
    const made = { m, key: job.key, list, box, on, order, lines: [], dots: [] };
    for (let n = 0; n < pairs.length; n += LINKS) {
      await cx.sleep(1);
      if (this.making !== job) return;
      made.lines.push(this.links(list, box, pairs.slice(n, n + LINKS), 0.7));
    }
    // By colour: the fewer paths, the cheaper each drawing.
    const some = order.filter(i => on[i]).sort((a, b) => m.pages[a].group - m.pages[b].group);
    for (let n = 0; n < some.length; n += DOTS) {
      await cx.sleep(1);
      if (this.making !== job) return;
      made.dots.push(...this.dots(list, box, some.slice(n, n + DOTS), m));
    }
    const last = this.made;
    Object.assign(this, { made, making: null, lit: null, over: -1 });
    // Pages have numbers of their own in each answer.
    const path = this.want ?? (last && this.chosen >= 0 ? last.m.pages[this.chosen]?.path : null);
    if (this.want || last?.m !== m) {
      const p = path && m.at.get(path);
      this.chosen = p ? p.i : -1;
      if (p && this.want) this.show(p.i);
    }
    this.want = null;
    cx.notify();
  }
  links(list, box, pairs, width) {
    if (!pairs.length) return null;
    const p = PathBuilder.stroke(width);
    for (const [a, b] of pairs) {
      p.move_to(share(list[a].x, box.x, box.w), share(list[a].y, box.y, box.h));
      p.line_to(share(list[b].x, box.x, box.w), share(list[b].y, box.y, box.h));
    }
    return p.build();
  }
  dots(list, box, which, m, grow = 0) {
    const by = new Map();
    for (const i of which) {
      const g = m.pages[i].group;
      if (!by.has(g)) by.set(g, PathBuilder.fill());
      const { x, y, r } = list[i];
      by.get(g).add_polygon((r > 7 ? LARGE : SMALL).map(([a, b]) => [share(x + a * (r + grow), box.x, box.w), share(y + b * (r + grow), box.y, box.h)]), true);
    }
    return [...by].map(([g, p]) => [g, p.build()]);
  }
  fit() {
    const g = this.ready();
    if (g && this.camera.w) this.camera.fit(bounds(g.list.filter((_, i) => g.on[i])));
  }
  // Brings a page to the middle and lights its links.
  show(i) {
    const g = this.made;
    this.chosen = i;
    if (!g?.list[i]) return;
    Object.assign(this.camera, { x: g.list[i].x, y: g.list[i].y, k: Math.max(this.camera.k, 0.9) });
    this.fitted = true;
  }
  // The page under the pointer or the chosen one with its neighbours, or what the search has found.
  light(g) {
    const i = this.over >= 0 ? this.over : this.chosen;
    const key = i >= 0 ? `p${i}` : this.found ? 'found' : '';
    if (this.lit?.key === key && this.lit.of === g && this.lit.found === this.found) return key ? this.lit : null;
    let which = [];
    let pairs = [];
    if (i >= 0 && g.on[i]) {
      which = [i, ...g.m.near[i].filter(j => g.on[j])];
      pairs = which.slice(1).map(j => [i, j]);
    } else if (this.found) which = this.found.map(path => g.m.at.get(path)?.i).filter(j => g.on[j]).slice(0, 300);
    this.lit = { key, of: g, found: this.found, i, which, lines: this.links(g.list, g.box, pairs, 1.4), dots: key ? this.dots(g.list, g.box, which, g.m, 0.8) : [] };
    return key ? this.lit : null;
  }
  draw(t) {
    const g = this.ready();
    const c = this.camera;
    const el = div().id('wk-map').relative().size_full().overflow_hidden().cursor_pointer().on_size_change((s, cx) => {
      c.size(s.width / zoom(), s.height / zoom());
      cx.notify();
    });
    if (!g || !c.w) return el;
    if (!this.fitted) {
      this.fitted = true;
      this.fit();
    }
    const [left, top] = c.screen(g.box.x, g.box.y);
    // A path takes no opacity of its element: it is in the colour.
    const layer = (path, col, part = 1) => window.paint_path(path, `${col.slice(0, 7)}${Math.round(part * 255).toString(16).padStart(2, '0')}`).absolute().left(left).top(top).w(g.box.w * c.k).h(g.box.h * c.k);
    const lit = this.light(g);
    const title = i => (g.m.pages[i].title.length > 34 ? `${g.m.pages[i].title.slice(0, 32)}…` : g.m.pages[i].title);
    const said = names(g.list, g.m.pages, g.on, c, lit ? { first: lit.i >= 0 ? [lit.i] : [], only: lit.which, most: 30 } : { order: g.order });
    return el
      .children(g.lines.map(p => layer(p, t.muted, lit ? 0.09 : 0.24)))
      .children(g.dots.map(([group, p]) => layer(p, color(t, group), lit ? 0.22 : 1)))
      .children(lit?.lines ? [layer(lit.lines, t.accent, 0.75)] : [])
      .children((lit?.dots ?? []).map(([group, p]) => layer(p, color(t, group))))
      .children(said.map(({ i, x, y }) => div().absolute().left(x - 110).top(y).w(220).flex().justify_center().child(div().px(3).rounded(4).text_size(i === lit?.i ? 13 : 11.5).line_height('15px').whitespace_nowrap().text_color(i === lit?.i ? t.foreground : t.muted).when(i === lit?.i, d => d.bg(t.popover).font_medium()).child(title(i)))))
      .on_mouse_down('left', (e, cx) => {
        cx.stop_propagation();
        this.drag = { x: e.position.x, y: e.position.y, far: false };
      })
      .on_window_mouse_move((e, cx) => {
        const d = this.drag;
        if (!d) return;
        if (e.pressed_button !== 'left') {
          this.drag = null;
          return;
        }
        const [dx, dy] = [e.position.x - d.x, e.position.y - d.y];
        if (!d.far && Math.hypot(dx, dy) < 4 * zoom()) return;
        c.pan(dx / zoom(), dy / zoom());
        Object.assign(d, { x: e.position.x, y: e.position.y, far: true });
        cx.notify();
      })
      .on_window_mouse_up('left', (_e, cx) => {
        const d = this.drag;
        this.drag = null;
        if (!d || d.far) return;
        this.chosen = this.over;
        this.pick(this.over);
        cx.notify();
      })
      .on_mouse_move((e, cx) => {
        if (this.drag) return;
        const at = inside(e);
        const over = at ? hit(g.list, g.on, c, ...at) : -1;
        if (over === this.over) return;
        this.over = over;
        cx.notify();
      })
      .on_hover((over, cx) => {
        if (over || this.over < 0 || this.drag) return;
        this.over = -1;
        cx.notify();
      })
      .on_scroll_wheel((e, cx) => {
        const at = inside(e);
        if (!at) return;
        cx.stop_propagation();
        c.zoom(Math.exp(Math.max(-60, Math.min(60, e.delta.y / zoom())) * 0.006), ...at);
        cx.notify();
      })
      .on_pinch((e, cx) => {
        const at = inside(e);
        c.zoom(1 + e.delta, ...(at ?? []));
        cx.notify();
      });
  }
}

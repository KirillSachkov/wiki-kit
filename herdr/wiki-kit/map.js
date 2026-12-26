// The graph drawn by Herdr: links and dots of a colour are paths in shares of one box. Handing paths to Herdr takes tens of milliseconds, more with each link,
// so they lie in views of their own that are drawn once: moving and zooming only move and stretch the box around them.
// Herdr stops a drawing that takes long: paths are built beforehand, a piece at a time, and each has a view for itself.
import { div, PathBuilder, View } from 'gpui-kit';
import { theme } from 'herdr';
import { bounds, Camera, hit, names, points, visible } from './model.js';
import { inside, zoom } from './parts.js';
import { color, placeAll, placed, store, watch } from './store.js';

const round = n => Array.from({ length: n }, (_, i) => [Math.cos((i * Math.PI * 2) / n), Math.sin((i * Math.PI * 2) / n)]);
// Nobody sees the corners of a small dot.
const [SMALL, LARGE] = [round(12), round(28)];
// How long a piece of the work may keep the window, in milliseconds, and how many links or dots go into one path.
const [PIECE, LINKS, DOTS] = [5, 800, 200];
const share = (v, from, all) => `${Math.round(((v - from) / all) * 1e6) / 1e4}%`;

function links(list, box, pairs, width) {
  if (!pairs.length) return null;
  const p = PathBuilder.stroke(width);
  for (const [a, b] of pairs) {
    p.move_to(share(list[a].x, box.x, box.w), share(list[a].y, box.y, box.h));
    p.line_to(share(list[b].x, box.x, box.w), share(list[b].y, box.y, box.h));
  }
  return p.build();
}
// Corners and not arcs: Herdr works an arc out anew in every frame.
function dots(list, box, which, m, grow = 0) {
  const by = new Map();
  for (const i of which) {
    const g = m.pages[i].group;
    if (!by.has(g)) by.set(g, PathBuilder.fill());
    const { x, y, r } = list[i];
    by.get(g).add_polygon((r > 7 ? LARGE : SMALL).map(([a, b]) => [share(x + a * (r + grow), box.x, box.w), share(y + b * (r + grow), box.y, box.h)]), true);
  }
  return [...by].map(([g, p]) => [g, p.build()]);
}

const keyOf = (m, off) => [m.base.path, m.shape, m.tint, [...off].sort().join('.')].join('|');
const PLAIN = new Set();
// The picture of a graph; the one with everything on is kept for the next window. Null: `alive` has said that nobody waits for it any more.
async function build(cx, m, graph, off, alive) {
  const key = keyOf(m, off);
  if (store.scene?.key === key) return store.scene;
  let began = Date.now();
  const rest = async () => {
    if (Date.now() - began < PIECE) return true;
    await cx.sleep(1);
    began = Date.now();
    return alive();
  };
  const list = points(graph);
  const on = visible(m, off);
  const box = bounds(list.filter((_, i) => on[i]));
  const order = list.map((_, i) => i).sort((a, b) => list[b].r - list[a].r);
  const pairs = [];
  for (let n = 0; n < m.edges.length; n += 2) if (on[m.edges[n]] && on[m.edges[n + 1]]) pairs.push([m.edges[n], m.edges[n + 1]]);
  const made = { m, key, list, box, on, order, lines: [], dots: [] };
  for (let n = 0; n < pairs.length; n += LINKS) {
    if (!await rest()) return null;
    made.lines.push(links(list, box, pairs.slice(n, n + LINKS), 0.7));
  }
  // By colour: the fewer paths, the cheaper each drawing.
  const some = order.filter(i => on[i]).sort((a, b) => m.pages[a].group - m.pages[b].group);
  for (let n = 0; n < some.length; n += DOTS) {
    if (!await rest()) return null;
    made.dots.push(...dots(list, box, some.slice(n, n + DOTS), m));
  }
  if (!off.size) store.scene = made;
  return made;
}
// Ahead of time, while the person looks at the tab: the window with the graph then opens with the picture in it.
export async function prepare(cx) {
  const { m } = store;
  if (!m || store.scene?.key === keyOf(m, PLAIN)) return;
  await placeAll();
  if (placed()) await build(cx, store.m, placed(), PLAIN, () => store.m?.shape === m.shape);
}

const layer = (path, col, part = 1) => window.paint_path(path, `${col.slice(0, 7)}${Math.round(part * 255).toString(16).padStart(2, '0')}`).absolute().inset_0();
// A view that draws what `draw` says and only when it is told to.
const view = (cx, draw) => cx.new(class extends View {
  render() {
    watch();
    return draw(theme());
  }
});

export class Map_ {
  // pick(i | -1): a page was pressed, or the empty place beside them. found: paths, because numbers change with the base.
  constructor(cx, pick) {
    Object.assign(this, { cx, pick, camera: new Camera(), over: -1, chosen: -1, found: null, off: new Set(), made: null, drag: null, fitted: false, lit: null });
    this.layers = [];
    this.bright = view(cx, t => div().size_full().relative().children(this.lit?.lines ? [layer(this.lit.lines, t.accent, 0.75)] : []).children((this.lit?.dots ?? []).map(([group, p]) => layer(p, color(t, group)))));
    this.view = view(cx, t => this.draw(t));
  }
  // Something about the picture has changed: what is lit is worked out anew, the rest stays.
  touch() {
    const was = this.lit;
    this.lit = this.light();
    if (this.lit !== was) this.cx.notify(this.bright);
    this.cx.notify(this.view);
  }
  // Another base or other switches are built aside, and the old picture stays until the new one is whole.
  ready() {
    const { m } = store;
    const graph = placed();
    if (!graph) return;
    const key = keyOf(m, this.off);
    if (this.made?.key === key) {
      // The same pages, their names may be new.
      this.made.m = m;
      return;
    }
    if (this.making === key) return;
    this.making = key;
    this.cx.spawn(async cx => {
      // Not from within a drawing.
      await cx.sleep(0);
      const made = await build(cx, m, graph, this.off, () => this.making === key);
      if (this.making === key) this.take(made, cx);
    });
  }
  take(made, cx) {
    const last = this.made;
    const old = last && this.chosen >= 0 ? last.m.pages[this.chosen]?.path : null;
    Object.assign(this, { made, making: null, lit: null, over: -1 });
    if (last && last.m.base.path !== made.m.base.path) this.fitted = false;
    // Pages have numbers of their own in each answer.
    this.chosen = made.m.at.get(this.want ?? old)?.i ?? -1;
    if (this.want && this.chosen >= 0) this.show(this.chosen);
    this.want = null;
    this.lay(made, cx);
    cx.notify();
  }
  // A few views in a frame: a large graph appears in a moment, and the window does not stop for it.
  async lay(made, cx) {
    const old = [...this.layers];
    const next = [...made.lines.map(p => t => layer(p, t.muted, 0.24)), ...made.dots.map(([group, p]) => t => layer(p, color(t, group)))].map(draw => view(cx, draw));
    this.layers = next.slice(0, 8);
    this.touch();
    for (let n = 8; n < next.length; n += 4) {
      await cx.sleep(1);
      if (this.made !== made) {
        // Those on screen are taken away by whoever came next.
        old.push(...next.slice(n));
        break;
      }
      this.layers = next.slice(0, n + 4);
      cx.notify(this.view);
    }
    await cx.sleep(50);
    for (const v of old) v.release();
  }
  fit() {
    const g = this.made;
    if (g && this.camera.w) this.camera.fit(bounds(g.list.filter((_, i) => g.on[i])));
    this.touch();
  }
  zoom(by) {
    this.camera.zoom(by);
    this.touch();
  }
  // Brings a page to the middle and lights its links.
  show(i) {
    const g = this.made;
    this.chosen = i;
    if (g?.on[i]) {
      Object.assign(this.camera, { x: g.list[i].x, y: g.list[i].y, k: Math.max(this.camera.k, 0.9) });
      this.fitted = true;
    }
    this.touch();
  }
  choose(i) {
    this.chosen = i;
    this.touch();
  }
  find(paths) {
    this.found = paths;
    this.touch();
  }
  // The page under the pointer or the chosen one with its neighbours, or what the search has found.
  light() {
    const g = this.made;
    if (!g) return null;
    const at = this.over >= 0 ? this.over : this.chosen;
    // A page that is read may be off the graph.
    const i = g.on[at] ? at : -1;
    const key = i >= 0 ? `p${i}` : this.found ? 'found' : '';
    if (!key) return null;
    if (this.lit?.key === key && this.lit.of === g && this.lit.found === this.found) return this.lit;
    let which = [];
    let pairs = [];
    if (i >= 0) {
      which = [i, ...g.m.near[i].filter(j => g.on[j])];
      pairs = which.slice(1).map(j => [i, j]);
    } else if (this.found) which = this.found.map(path => g.m.at.get(path)?.i).filter(j => g.on[j]).slice(0, 300);
    return { key, of: g, found: this.found, i, which, lines: links(g.list, g.box, pairs, 1.4), dots: dots(g.list, g.box, which, g.m, 0.8) };
  }
  draw(t) {
    const g = this.made;
    const c = this.camera;
    const el = div().id('wk-map').relative().size_full().overflow_hidden().cursor_pointer().on_size_change((s, cx) => {
      c.size(s.width / zoom(), s.height / zoom());
      // A page opened beside the map takes room from it: its dot stays in sight.
      if (this.made?.on[this.chosen]) c.keep(this.made.list[this.chosen]);
      cx.notify();
    });
    if (!g || !c.w) return el;
    if (!this.fitted) {
      this.fitted = true;
      c.fit(bounds(g.list.filter((_, i) => g.on[i])));
    }
    const [left, top] = c.screen(g.box.x, g.box.y);
    const { lit } = this;
    const box = () => div().absolute().left(left).top(top).w(g.box.w * c.k).h(g.box.h * c.k);
    const title = i => (g.m.pages[i].title.length > 34 ? `${g.m.pages[i].title.slice(0, 32)}…` : g.m.pages[i].title);
    const said = names(g.list, g.m.pages, g.on, c, lit ? { first: lit.i >= 0 ? [lit.i] : [], only: lit.which, most: 30 } : { order: g.order });
    return el
      .child(box().children(this.layers.map(v => div().absolute().inset_0().child(v))))
      // What is lit lies above a veil over the rest.
      .children(lit ? [div().absolute().inset_0().bg(`${t.background.slice(0, 7)}c0`), box().child(this.bright)] : [])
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
        this.choose(this.over);
        this.pick(this.over);
      })
      .on_mouse_move((e, cx) => {
        if (this.drag) return;
        const at = inside(e);
        const over = at ? hit(g.list, g.on, c, ...at) : -1;
        if (over === this.over) return;
        this.over = over;
        this.touch();
      })
      .on_hover((over, cx) => {
        if (over || this.over < 0 || this.drag) return;
        this.over = -1;
        this.touch();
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

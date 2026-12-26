// What a base means for a window, apart from any drawing: the tab in Herdr and the page in the browser both run this file. tests/model.test.mjs checks it.

// Eight colours in the order they are handed out: neighbours differ for every kind of sight, on dark and on light.
const DARK = ['#338ced', '#e76624', '#00a888', '#d28e05', '#e24d8b', '#0aac23', '#9887ef', '#eb6263'];
const LIGHT = ['#257de0', '#f47230', '#00b894', '#f2a600', '#ee7fac', '#008a17', '#6a4ce2', '#ec4647'];
export const colorOf = (look, group, dark, plain) => look.groups[group]?.color ?? (group ? (dark ? DARK : LIGHT)[(group - 1) % 8] : plain);

// Does `work` for the newest value at once, and one at a time: what came in between is passed over. So an answer is never awaited longer than it takes.
export function newest(work) {
  let [next, waits, busy] = [null, false, false];
  return async value => {
    [next, waits] = [value, true];
    if (busy) return;
    busy = true;
    try {
      while (waits) {
        waits = false;
        await work(next);
      }
    } finally {
      busy = false;
    }
  };
}

// The answer to "look" with names in place of numbers.
export function model(look) {
  const pages = look.pages.map(([path, title, group, links, aside, changed], i) => {
    const cut = path.lastIndexOf('/');
    return { i, path, title, group, links, aside: Boolean(aside), changed, dir: path.slice(0, Math.max(0, cut)), name: path.slice(cut + 1) };
  });
  const near = pages.map(() => []);
  for (let n = 0; n < look.edges.length; n += 2) {
    const [a, b] = [look.edges[n], look.edges[n + 1]];
    near[a].push(b);
    near[b].push(a);
  }
  // How many pages and links the graph has.
  let linked = 0;
  for (let n = 0; n < look.edges.length; n += 2) if (!pages[look.edges[n]].aside && !pages[look.edges[n + 1]].aside) linked++;
  const files = (look.files ?? []).map(([path, size, changed, page, aside], i) => ({ i, path, size, changed, page: pages[page] ?? null, aside: Boolean(aside), name: path.slice(path.lastIndexOf('/') + 1) }));
  return { ...look, pages, files, fileAt: new Map(files.map(f => [f.path, f])), drawn: { pages: pages.filter(p => !p.aside).length, links: linked }, tint: pages.map(p => (p.aside ? -1 - p.group : p.group)).join(), near: near.map(l => [...new Set(l)]), at: new Map(pages.map(p => [p.path, p])) };
}

// Folders with their pages: { path, name, count, dirs, pages }.
export function tree(pages) {
  const top = { path: '', name: '', count: 0, dirs: [], pages: [] };
  const known = new Map([['', top]]);
  const dir = path => {
    let d = known.get(path);
    if (d) return d;
    const cut = path.lastIndexOf('/');
    d = { path, name: path.slice(cut + 1), count: 0, dirs: [], pages: [] };
    known.set(path, d);
    dir(path.slice(0, Math.max(0, cut))).dirs.push(d);
    return d;
  };
  for (const p of pages) {
    dir(p.dir).pages.push(p);
    for (let at = p.dir; ; at = at.slice(0, Math.max(0, at.lastIndexOf('/')))) {
      dir(at).count++;
      if (!at) break;
    }
  }
  const byName = (a, b) => (a.name.toLowerCase() < b.name.toLowerCase() ? -1 : 1);
  for (const d of known.values()) d.dirs.sort(byName);
  return top;
}
// The lines of a tree on screen: folders first, what is closed holds its own back.
export function rows(top, open) {
  const out = [];
  const go = (d, depth) => {
    for (const x of d.dirs) {
      out.push({ dir: x, depth, open: open.has(x.path) });
      if (open.has(x.path)) go(x, depth + 1);
    }
    for (const p of d.pages) out.push({ page: p, depth });
  };
  go(top, 0);
  return out;
}
// The documents a person looks for: the newest first, what is kept aside is left out.
export const documents = files => files.filter(f => !f.aside).sort((a, b) => b.changed - a.changed);
// [number, "B" | "KB" | "MB"], and what kind of a file it is by its name.
export const sizeOf = n => (n < 1024 ? [n, 'B'] : n < 1 << 20 ? [Math.ceil(n / 1024), 'KB'] : [Math.round((n / (1 << 20)) * 10) / 10, 'MB']);
export const kindOf = name => (/\.([^.]+)$/.exec(name)?.[1] ?? '').slice(0, 5).toUpperCase();
export const above = path => path.split('/').slice(0, -1).map((_, i, all) => all.slice(0, i + 1).join('/'));
export const recent = (pages, n = 40) => [...pages].sort((a, b) => b.changed - a.changed).slice(0, n);

// How long ago: [number, "now" | "min" | "hour" | "day" | "month"].
export function ago(then, now = Date.now()) {
  const min = Math.max(0, Math.floor((now - then) / 60000));
  if (min < 1) return [0, 'now'];
  if (min < 60) return [min, 'min'];
  if (min < 1440) return [Math.floor(min / 60), 'hour'];
  if (min < 1440 * 60) return [Math.floor(min / 1440), 'day'];
  return [Math.floor(min / 1440 / 30), 'month'];
}

// --- The graph

export const points = graph => Array.from({ length: graph.at.length / 2 }, (_, i) => ({ x: graph.at[i * 2], y: graph.at[i * 2 + 1], r: graph.size[i] }));
export function bounds(list) {
  if (!list.length) return { x: -50, y: -50, w: 100, h: 100 };
  let [x, y, r, b] = [Infinity, Infinity, -Infinity, -Infinity];
  for (const p of list) {
    x = Math.min(x, p.x - p.r);
    y = Math.min(y, p.y - p.r);
    r = Math.max(r, p.x + p.r);
    b = Math.max(b, p.y + p.r);
  }
  return { x, y, w: Math.max(1, r - x), h: Math.max(1, b - y) };
}

const [FAR, CLOSE] = [0.05, 4];
// What part of the graph is on screen: the point in the middle and how many pixels one step takes.
export class Camera {
  constructor() {
    Object.assign(this, { x: 0, y: 0, k: 1, w: 0, h: 0 });
  }
  size(w, h) {
    const first = !this.w;
    Object.assign(this, { w, h });
    return first;
  }
  fit(box, edge = 40) {
    this.x = box.x + box.w / 2;
    this.y = box.y + box.h / 2;
    this.k = Math.min(2, Math.max(FAR, Math.min((this.w - edge * 2) / box.w, (this.h - edge * 2) / box.h)));
  }
  screen(x, y) {
    return [(x - this.x) * this.k + this.w / 2, (y - this.y) * this.k + this.h / 2];
  }
  world(sx, sy) {
    return [(sx - this.w / 2) / this.k + this.x, (sy - this.h / 2) / this.k + this.y];
  }
  // The smallest move that brings a dot away from the edge.
  keep({ x, y }, edge = 50) {
    const [sx, sy] = this.screen(x, y);
    const off = (at, size) => (at < edge ? at - edge : at > size - edge ? at - size + edge : 0);
    this.x += off(sx, this.w) / this.k;
    this.y += off(sy, this.h) / this.k;
  }
  pan(dx, dy) {
    this.x -= dx / this.k;
    this.y -= dy / this.k;
  }
  // What is under the pointer stays under it.
  zoom(by, sx = this.w / 2, sy = this.h / 2) {
    const [x, y] = this.world(sx, sy);
    this.k = Math.min(CLOSE, Math.max(FAR, this.k * by));
    this.x = x - (sx - this.w / 2) / this.k;
    this.y = y - (sy - this.h / 2) / this.k;
  }
}
// The page under a place of the screen. A small one is caught from a little farther.
export function hit(list, on, camera, sx, sy) {
  const [x, y] = camera.world(sx, sy);
  let best = -1;
  let close = Infinity;
  for (let i = 0; i < list.length; i++) {
    if (!on[i]) continue;
    const p = list[i];
    const d = Math.hypot(p.x - x, p.y - y) - p.r;
    if (d < 6 / camera.k && d < close) {
      close = d;
      best = i;
    }
  }
  return best;
}
// Which names there is room for: the ones asked for first, then those with most links. { i, x, y } on the screen.
export function names(list, pages, on, camera, { first = [], only = null, order = null, most = 36, wide = 6.4 } = {}) {
  // `order`: all pages, those with most links first. It is worked out once, a sorting costs more than the rest of a drawing.
  const rest = !only && order ? order : [...(only ?? pages.map(p => p.i))].sort((a, b) => list[b].r - list[a].r);
  const taken = [];
  const out = [];
  for (const i of [...first, ...rest]) {
    if (out.length >= most) break;
    const must = first.includes(i);
    if (!on[i] || must && out.some(o => o.i === i)) continue;
    // A dot too small to be seen says nothing with a name either.
    if (!must && !only && list[i].r * camera.k < 6.5) break;
    const [x, y] = camera.screen(list[i].x, list[i].y);
    if (x < 0 || y < 0 || x > camera.w || y > camera.h) continue;
    const half = Math.min(32, pages[i].title.length) * wide / 2;
    const top = y + list[i].r * camera.k + 3;
    const box = [x - half, top, x + half, top + 16];
    if (!must && taken.some(t => box[0] < t[2] && box[2] > t[0] && box[1] < t[3] && box[3] > t[1])) continue;
    taken.push(box);
    out.push({ i, x, y: top, half });
  }
  return out;
}
// Pages that stand on the graph: none that is kept aside, and a folder may be switched off.
export const visible = (m, off = new Set()) => m.pages.map(p => !p.aside && !off.has(p.group));

// page:a%20b.md#heading => { page, slug }, file:/x => { file }, https://… => { url }; what leads nowhere is null.
export function target(address) {
  const of = s => {
    try {
      return decodeURIComponent(s);
    } catch {
      return s;
    }
  };
  if (address.startsWith('page:')) {
    const [path, slug = ''] = address.slice(5).split('#');
    return { page: of(path), slug: of(slug) };
  }
  if (address.startsWith('file:')) return { file: of(address.slice(5)) };
  return /^(https?:\/\/|mailto:|obsidian:)/i.test(address) ? { url: address } : null;
}
// The place in a text where its line `n` begins and ends, counted from 1.
export function lineAt(text, n) {
  let from = 0;
  for (let i = 1; i < n; i++) {
    const next = text.indexOf('\n', from);
    if (next < 0) return null;
    from = next + 1;
  }
  const to = text.indexOf('\n', from);
  return [from, to < 0 ? text.length : to];
}

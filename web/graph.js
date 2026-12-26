// The graph on a canvas. What is where, which page is under the pointer and which names fit is decided by model.js, the same as in Herdr.
import { bounds, Camera, colorOf, hit, names, points, visible } from './model.js';

const css = name => getComputedStyle(document.documentElement).getPropertyValue(name).trim();
export const night = matchMedia('(prefers-color-scheme: dark)');

export class Graph {
  // pick(i | -1): a page was pressed, or the empty place beside them. found: paths, because numbers change with the base.
  constructor(canvas, pick) {
    Object.assign(this, { canvas, pick, camera: new Camera(), over: -1, chosen: -1, found: null, off: new Set(), aside: true, hold: new Map() });
    new ResizeObserver(() => this.resize()).observe(canvas);
    night.addEventListener('change', () => this.draw());
    canvas.addEventListener('pointerdown', e => this.down(e));
    canvas.addEventListener('pointermove', e => this.move(e));
    for (const name of ['pointerup', 'pointercancel']) canvas.addEventListener(name, e => this.up(e, name === 'pointerup'));
    canvas.addEventListener('pointerleave', () => !this.hold.size && this.light(-1));
    canvas.addEventListener('wheel', e => {
      e.preventDefault();
      const step = Math.max(-60, Math.min(60, e.deltaMode ? e.deltaY * 20 : e.deltaY));
      this.camera.zoom(Math.exp(-step * (e.ctrlKey ? 0.018 : 0.006)), ...this.at(e));
      this.draw();
    }, { passive: false });
    canvas.addEventListener('keydown', e => {
      const by = { ArrowLeft: [60, 0], ArrowRight: [-60, 0], ArrowUp: [0, 60], ArrowDown: [0, -60] }[e.key];
      if (by) this.camera.pan(...by);
      else if (e.key === '+' || e.key === '=') this.camera.zoom(1.3);
      else if (e.key === '-') this.camera.zoom(0.77);
      else if (e.key === '0') this.fit();
      else return;
      e.preventDefault();
      this.draw();
    });
  }
  set(m, graph) {
    const path = this.m?.pages[this.chosen]?.path;
    const same = this.m?.base.path === m.base.path;
    Object.assign(this, { m, list: points(graph), over: -1 });
    if (!same) this.off = new Set();
    this.order = this.list.map((_, i) => i).sort((a, b) => this.list[b].r - this.list[a].r);
    this.chosen = same ? m.at.get(path)?.i ?? -1 : -1;
    this.sift();
    if (!same) this.fitted = false;
    this.draw();
  }
  sift() {
    this.on = visible(this.m, { off: this.off, aside: this.aside });
    this.draw();
  }
  resize() {
    const { width, height } = this.canvas.getBoundingClientRect();
    if (!width) return;
    this.scale = devicePixelRatio || 1;
    this.canvas.width = width * this.scale;
    this.canvas.height = height * this.scale;
    this.camera.size(width, height);
    this.draw();
  }
  fit() {
    this.camera.fit(bounds(this.list.filter((_, i) => this.on[i])));
    this.draw();
  }
  show(i, move = true) {
    this.chosen = i;
    if (i >= 0 && move && this.list) {
      const [x, y] = this.camera.screen(this.list[i].x, this.list[i].y);
      const out = x < 60 || y < 60 || x > this.camera.w - 60 || y > this.camera.h - 60;
      if (out) Object.assign(this.camera, { x: this.list[i].x, y: this.list[i].y, k: Math.max(this.camera.k, 0.9) });
      this.fitted = true;
    }
    this.draw();
  }
  at(e) {
    const box = this.canvas.getBoundingClientRect();
    return [e.clientX - box.left, e.clientY - box.top];
  }
  light(i) {
    if (i === this.over) return;
    this.over = i;
    this.canvas.classList.toggle('over', i >= 0);
    this.draw();
  }
  down(e) {
    if (e.button) return;
    this.canvas.setPointerCapture(e.pointerId);
    this.hold.set(e.pointerId, this.at(e));
    this.far = this.hold.size > 1;
  }
  move(e) {
    const now = this.at(e);
    const was = this.hold.get(e.pointerId);
    if (!was) {
      if (this.m) this.light(hit(this.list, this.on, this.camera, ...now));
      return;
    }
    if (this.hold.size === 2) {
      // Two fingers: the graph follows both.
      const other = [...this.hold].find(([id]) => id !== e.pointerId)[1];
      const long = p => Math.hypot(p[0] - other[0], p[1] - other[1]) || 1;
      this.camera.pan((now[0] - was[0]) / 2, (now[1] - was[1]) / 2);
      this.camera.zoom(long(now) / long(was), (now[0] + other[0]) / 2, (now[1] + other[1]) / 2);
    } else {
      if (!this.far && Math.hypot(now[0] - was[0], now[1] - was[1]) < 4) return;
      this.far = true;
      this.camera.pan(now[0] - was[0], now[1] - was[1]);
    }
    this.hold.set(e.pointerId, now);
    this.draw();
  }
  up(e, done) {
    const was = this.hold.get(e.pointerId);
    if (!this.hold.delete(e.pointerId) || !done || this.far || !this.m) return;
    const i = hit(this.list, this.on, this.camera, ...was);
    this.chosen = i;
    this.pick(i);
    this.draw();
  }
  draw() {
    if (this.wait || !this.m) return;
    this.wait = requestAnimationFrame(() => {
      this.wait = null;
      this.paint();
    });
  }
  paint() {
    const { camera: c, m, list, on } = this;
    if (!c.w) return;
    if (!this.fitted) {
      this.fitted = true;
      c.fit(bounds(list.filter((_, i) => on[i])));
    }
    const x = this.canvas.getContext('2d');
    const [fg, muted, dim, link, ground] = ['--fg', '--muted', '--dim', '--link', '--graph'].map(css);
    const place = () => x.setTransform(c.k * this.scale, 0, 0, c.k * this.scale, (c.w / 2 - c.x * c.k) * this.scale, (c.h / 2 - c.y * c.k) * this.scale);
    x.setTransform(1, 0, 0, 1, 0, 0);
    x.clearRect(0, 0, this.canvas.width, this.canvas.height);
    place();
    const i = this.over >= 0 ? this.over : this.chosen;
    const lit = i >= 0 && on[i] ? [i, ...m.near[i].filter(j => on[j])] : this.found?.map(path => m.at.get(path)?.i).filter(j => on[j]) ?? null;
    x.strokeStyle = muted;
    x.globalAlpha = lit ? 0.08 : 0.24;
    x.lineWidth = 0.7 / c.k;
    x.beginPath();
    for (let n = 0; n < m.edges.length; n += 2) {
      const [a, b] = [m.edges[n], m.edges[n + 1]];
      if (!on[a] || !on[b]) continue;
      x.moveTo(list[a].x, list[a].y);
      x.lineTo(list[b].x, list[b].y);
    }
    x.stroke();
    const dots = (which, grow) => {
      const by = new Map();
      for (const j of which) {
        const g = m.pages[j].group;
        if (!by.has(g)) by.set(g, new Path2D());
        by.get(g).moveTo(list[j].x + list[j].r + grow, list[j].y);
        by.get(g).arc(list[j].x, list[j].y, list[j].r + grow, 0, Math.PI * 2);
      }
      for (const [g, p] of by) {
        x.fillStyle = colorOf(m, g, night.matches, dim);
        x.fill(p);
      }
    };
    x.globalAlpha = lit ? 0.2 : 1;
    dots(this.order.filter(j => on[j]), 0);
    x.globalAlpha = 1;
    if (lit) {
      if (i >= 0) {
        x.strokeStyle = link;
        x.lineWidth = 1.4 / c.k;
        x.globalAlpha = 0.7;
        x.beginPath();
        for (const j of lit.slice(1)) {
          x.moveTo(list[i].x, list[i].y);
          x.lineTo(list[j].x, list[j].y);
        }
        x.stroke();
        x.globalAlpha = 1;
      }
      dots(lit, 0.8);
    }
    x.setTransform(this.scale, 0, 0, this.scale, 0, 0);
    x.textAlign = 'center';
    x.textBaseline = 'top';
    x.lineJoin = 'round';
    for (const n of names(list, m.pages, on, c, lit ? { first: i >= 0 ? [i] : [], only: lit, most: 36 } : { order: this.order })) {
      const title = m.pages[n.i].title;
      x.font = `${n.i === i ? '600 13px' : '11.5px'} system-ui, sans-serif`;
      x.strokeStyle = ground;
      x.lineWidth = 3;
      x.fillStyle = n.i === i ? fg : muted;
      const text = title.length > 34 ? `${title.slice(0, 32)}…` : title;
      x.strokeText(text, n.x, n.y);
      x.fillText(text, n.x, n.y);
    }
  }
}

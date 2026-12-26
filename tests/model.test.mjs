// What the tab and the page in the browser share: node --test tests/*.test.mjs
import assert from 'node:assert/strict';
import test from 'node:test';
import { above, ago, bounds, Camera, colorOf, documents, hit, kindOf, lineAt, model, names, newest, points, recent, rows, sizeOf, target, tree, visible } from '../herdr/wiki-kit/model.js';

const look = { groups: [{ name: '' }, { name: 'topics' }, { name: 'raw', color: '#123456' }], pages: [['index.md', 'Shop', 0, 2, 0, 3], ['topics/pay.md', 'Payments', 1, 1, 0, 9], ['topics/old/x.md', 'X', 1, 1, 1, 1], ['raw/t.md', 'T', 2, 0, 1, 5]], edges: [0, 1, 1, 0, 0, 2] };
const graph = { at: [0, 0, 100, 0, 0, 100, 300, 300], size: [10, 6, 5, 4] };

test('pages know their neighbours once', () => {
  const m = model(look);
  assert.deepEqual(m.near, [[1, 2], [0], [0], []]);
  assert.equal(m.at.get('topics/pay.md').title, 'Payments');
  assert.deepEqual([m.pages[2].dir, m.pages[2].name, m.pages[2].aside], ['topics/old', 'x.md', true]);
});
test('a tree counts all below and shows what is open', () => {
  const t = tree(model(look).pages);
  assert.deepEqual(t.dirs.map(d => [d.name, d.count]), [['raw', 1], ['topics', 2]]);
  assert.deepEqual(rows(t, new Set()).map(r => r.dir?.name ?? r.page.title), ['raw', 'topics', 'Shop']);
  assert.deepEqual(rows(t, new Set(['topics'])).map(r => [r.dir?.name ?? r.page.title, r.depth]), [['raw', 0], ['topics', 0], ['old', 1], ['Payments', 1], ['Shop', 0]]);
  assert.deepEqual(above('topics/old/x.md'), ['topics', 'topics/old']);
});
test('recent pages and their age', () => {
  assert.deepEqual(recent(model(look).pages, 2).map(p => p.title), ['Payments', 'T']);
  assert.deepEqual([0, 5, 60, 1440, 1440 * 90].map(min => ago(0, min * 60000)), [[0, 'now'], [5, 'min'], [1, 'hour'], [1, 'day'], [3, 'month']]);
});
test('what is under the pointer stays under it', () => {
  const c = new Camera();
  c.size(800, 600);
  c.fit(bounds(points(graph)));
  const [x, y] = c.world(500, 200);
  c.zoom(1.5, 500, 200);
  const now = c.world(500, 200);
  assert.ok(Math.abs(now[0] - x) < 1e-9 && Math.abs(now[1] - y) < 1e-9);
  c.zoom(1000);
  assert.equal(c.k, 4);
});
test('a page is caught near its edge, one switched off is not', () => {
  const [m, list, c] = [model(look), points(graph), new Camera()];
  c.size(800, 600);
  const at = (i, dx = 0) => (([x, y]) => [x + dx, y])(c.screen(list[i].x, list[i].y));
  assert.equal(hit(list, visible(m), c, ...at(1, 10)), 1);
  assert.equal(hit(list, visible(m), c, ...at(1, 20)), -1);
  assert.equal(hit(list, visible(m, new Set([1])), c, ...at(1)), -1);
  // What is kept aside is not there at all.
  assert.deepEqual([visible(m), m.drawn], [[true, true, false, false], { pages: 2, links: 2 }]);
});
test('names do not lie on one another', () => {
  const [m, c] = [model(look), new Camera()];
  c.size(800, 600);
  const list = [{ x: 0, y: 0, r: 10 }, { x: 5, y: 0, r: 9 }, { x: 0, y: 100, r: 8 }, { x: 0, y: 200, r: 2 }];
  assert.deepEqual(names(list, m.pages, m.pages.map(() => true), c).map(n => n.i), [0, 2]);
  assert.deepEqual(names(list, m.pages, m.pages.map(() => true), c, { first: [1], only: [1, 0] }).map(n => n.i), [1]);
});
test('colours: of the person first, then by turns', () => {
  assert.equal(colorOf(look, 2, true, '#777'), '#123456');
  assert.equal(colorOf(look, 0, true, '#777'), '#777');
  assert.notEqual(colorOf(look, 1, true, '#777'), colorOf(look, 1, false, '#777'));
});
test('the newest question is answered, those between are passed over', async () => {
  const [asked, free] = [[], []];
  const ask = newest(async v => {
    asked.push(v);
    await new Promise(done => free.push(done));
    if (v === 'c') throw new Error('no answer');
  });
  const all = [ask('a'), ask('ab'), ask('abc')];
  assert.deepEqual(asked, ['a']);
  free[0]();
  await all[1];
  await new Promise(setImmediate);
  assert.deepEqual(asked, ['a', 'abc']);
  free[1]();
  await all[0];
  const bad = ask('c');
  free[2]();
  await assert.rejects(bad);
  ask('d');
  assert.deepEqual(asked, ['a', 'abc', 'c', 'd']);
});
test('addresses in a page', () => {
  assert.deepEqual(target('page:a%20b.md#one'), { page: 'a b.md', slug: 'one' });
  assert.deepEqual(target('file:/x/%D1%8F'), { file: '/x/я' });
  assert.deepEqual(target('https://example.com'), { url: 'https://example.com' });
  assert.equal(target('javascript:alert(1)'), null);
  assert.equal(target('none:'), null);
  assert.deepEqual([lineAt('a\nbc\nd', 2), lineAt('a\nbc\nd', 3), lineAt('a', 5)], [[2, 4], [5, 6], null]);
});
test('a dot stays in sight when the map grows small', () => {
  const c = new Camera();
  c.size(400, 800);
  c.keep({ x: 0, y: 300 });
  assert.deepEqual([c.x, c.y], [0, 0]);
  c.size(400, 400);
  c.keep({ x: 0, y: 300 });
  assert.deepEqual(c.screen(0, 300), [200, 350]);
  c.keep({ x: -900, y: 300 });
  assert.deepEqual(c.screen(-900, 300), [50, 350]);
});
test('documents know their page, the newest first', () => {
  const m = model({ pages: [['a.md', 'A', 0, 0, 0, 1]], edges: [], groups: [], files: [['x/old.pdf', 900, 1, 0, 0], ['raw/y.json', 1, 9, -1, 1], ['new.tar.gz', 2.5 * 1048576, 5, -1, 0]] });
  assert.deepEqual(documents(m.files).map(f => [f.name, f.page?.title ?? null]), [['new.tar.gz', null], ['old.pdf', 'A']]);
  assert.deepEqual([sizeOf(900), sizeOf(1025), sizeOf(2.5 * 1048576)], [[900, 'B'], [2, 'KB'], [2.5, 'MB']]);
  assert.deepEqual([kindOf('a.b.pdf'), kindOf('README')], ['PDF', '']);
});

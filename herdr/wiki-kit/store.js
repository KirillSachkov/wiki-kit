// What the tab and the window know together. Module code runs once for both, so this is one copy; `turned` draws both anew.
import { exec, home, openOverlay, run, setShared, shared, theme, watchFolder } from 'herdr';
import { colorOf, model } from './model.js';
import place from './place.js';
import { L } from './words.js';

export const SELF = 'wiki-kit';
const TURN = 'wiki-kit.turn';

// m: the base as model() makes it. none: no base is connected. graph: places of the pages, for the shape of m. scene: the picture of them (map.js).
// pages: those read since the base last changed. left: { path } that was read on the graph over the window when it was closed.
export const store = { m: null, none: false, gone: null, bases: [], version: '', error: null, stamp: null, graph: null, scene: null, pages: new Map(), asked: 0, left: null };
let turn = 0;
export const turned = () => setShared(TURN, ++turn);
export const watch = () => shared(TURN);

export async function ask(question, data = {}, timeout = 30000) {
  const line = ['ask', JSON.stringify({ ask: question, ...data })];
  let out;
  try {
    out = await exec(place.program, line, { timeout }).catch(() => exec('wiki-kit', line, { timeout }));
  } catch {
    throw new Error(L('The program does not answer. Put the tab in anew: wiki-kit herdr', 'Программа не отвечает. Поставь вкладку заново: wiki-kit herdr'));
  }
  let answer;
  try {
    answer = JSON.parse(out.stdout);
  } catch {
    throw new Error(out.stderr.trim().split('\n').at(-1) || L('The program did not answer', 'Программа не ответила'));
  }
  if (answer.error) throw new Error(answer.error);
  return answer;
}

let looking = null;
// Asks for the base anew; what has not changed costs the program a walk over the names of files.
export function look() {
  return (looking ??= (async () => {
    try {
      const a = await ask('look', store.stamp && !store.error ? { have: store.stamp } : {});
      if (a.same) return;
      Object.assign(store, { error: null, version: a.version, bases: a.bases, none: Boolean(a.none), gone: a.gone ?? null, stamp: a.stamp ?? null });
      store.m = a.pages ? model(a) : null;
      store.pages.clear();
      turned();
    } catch (e) {
      if (e.message !== store.error) {
        store.error = e.message;
        turned();
      }
    } finally {
      looking = null;
      store.asked = Date.now();
    }
  })());
}
export async function act(question, data) {
  try {
    await ask(question, data);
    store.stamp = null;
    await look();
  } catch (e) {
    store.error = e.message;
    turned();
  }
}
// Places for the pages of the base. A base that has changed meanwhile is asked once more.
export const placed = () => (store.m && store.graph?.shape === store.m.shape ? store.graph : null);
export async function placeAll() {
  if (!store.m || placed()) return;
  store.graph = await ask('graph', { base: store.m.base.name });
  if (!placed()) store.stamp = null;
  turned();
}

// Agents write pages without a word. The system tells of it; where it can't, the base is asked every few seconds. `wanted`: somebody sees the tab.
const [OFTEN, SELDOM] = [3000, 15000];
export function keepFresh(cx, wanted) {
  let [watch, told, seen, deaf] = [null, false, false, null];
  const fresh = () => {
    told = false;
    return look();
  };
  const follow = async dir => {
    watch = { dir };
    try {
      while (store.m?.base.path === dir) {
        watch.wait = watchFolder(dir);
        await watch.wait;
        // Agents write several files at a time.
        await cx.sleep(120);
        told = true;
        if (wanted()) await fresh();
      }
    } catch {
      deaf = dir;
    }
    watch = null;
  };
  cx.timer.every(500, () => {
    const now = wanted();
    const dir = store.m?.base.path;
    if (now && (told || !seen || Date.now() - store.asked > (watch ? SELDOM : OFTEN))) fresh();
    seen = now;
    if (watch && watch.dir !== dir) watch.wait?.cancel();
    else if (!watch && dir && dir !== deaf) cx.spawn(() => follow(dir));
  });
}

// To herdr-kit: { what: "file", row: { path } } or { what: "words", row: { text } }.
const please = (what, row) => {
  setShared('kit.do', { what, row, at: Date.now() });
  run('kit.do');
};
export const openFile = path => please('file', { path });
export const tell = text => please('words', { text });
export const browse = page => exec(place.program, ['open', ...(page ? [page] : [])], { timeout: 30000 }).catch(e => {
  store.error = e.message;
  turned();
});
export const outside = url => exec(...({ '/': ['open', [url]] }[home()[0]] ? ['sh', ['-c', 'if command -v open >/dev/null 2>&1; then open "$1"; else xdg-open "$1"; fi', 'sh', url]] : ['rundll32', ['url.dll,FileProtocolHandler', url]])).catch(() => {});

const light = c => [1, 3, 5].reduce((s, i, n) => s + parseInt(c.slice(i, i + 2), 16) * [0.3, 0.59, 0.11][n], 0) > 120;
// Light words mean a dark page.
export const dark = () => light(theme().foreground);
export const color = (t, group) => colorOf(store.m, group, light(t.foreground), t.dim);

export const showGraph = page => openOverlay({ mod: SELF, kind: 'dialog', frame: 'none', width: 0.94, height: 0.92, props: { role: 'graph', page: page ?? null } });

//! Where the pages stand on the graph: linked ones pull each other, all push apart. The same base gives the same picture,
//! and a page more moves its neighbours only: the places of last time are the start of the next.
use crate::{base::Base, system};
use rayon::prelude::*;
use std::{collections::HashMap, fs, hash::{DefaultHasher, Hash, Hasher}, path::PathBuf};

const LINK: f64 = 34.0;
const PUSH: f64 = -46.0;
const CENTRE: f64 = 0.055;
const NEAR: f64 = 0.85;

/// A place and a size for every page, in the order of the pages; a page kept aside has neither.
pub struct Graph { pub at: Vec<(f64, f64)>, pub size: Vec<f64>, pub shape: String }

pub fn size(links: usize) -> f64 { (2.4 + 1.15 * (links as f64).sqrt()).min(17.0) }

fn file(base: &Base) -> PathBuf {
    let mut h = DefaultHasher::new();
    base.root.hash(&mut h);
    system::cache_dir().join(format!("graph-{:016x}.json", h.finish()))
}

/// What is kept aside stays off the graph: it would hide the rest, and it does not move the others either.
pub fn graph(base: &Base) -> Graph {
    let all = base.edges();
    let on: Vec<usize> = (0..base.pages.len()).filter(|i| !base.pages[*i].aside).collect();
    let mut number = vec![usize::MAX; base.pages.len()];
    for (n, i) in on.iter().enumerate() { number[*i] = n; }
    let edges: Vec<(usize, usize)> = all.iter().map(|(a, b)| (number[*a], number[*b])).filter(|(a, b)| *a != usize::MAX && *b != usize::MAX).collect();
    let mut degree = vec![0; on.len()];
    for (a, b) in &edges { degree[*a] += 1; degree[*b] += 1; }
    let sizes: Vec<f64> = degree.iter().map(|d| size(*d)).collect();
    let at = places(base, &on, &edges, &degree, &sizes);
    let mut g = Graph { at: vec![(0.0, 0.0); base.pages.len()], size: vec![0.0; base.pages.len()], shape: shape(base, &all) };
    for (n, i) in on.into_iter().enumerate() { g.at[i] = at[n]; g.size[i] = sizes[n]; }
    g
}
fn places(base: &Base, on: &[usize], edges: &[(usize, usize)], degree: &[usize], size: &[f64]) -> Vec<(f64, f64)> {
    let path = |i: &usize| base.pages[*i].path.as_str();
    let shape = mark(on.iter().map(path), edges);
    type Kept = (String, HashMap<String, (f64, f64)>);
    let kept: Option<Kept> = fs::read_to_string(file(base)).ok().and_then(|s| serde_json::from_str(&s).ok());
    let known: Vec<Option<(f64, f64)>> = match &kept { Some((_, m)) => on.iter().map(|i| m.get(path(i)).copied()).collect(), None => vec![None; on.len()] };
    if kept.is_some_and(|(s, _)| s == shape) && known.iter().all(Option::is_some) { return known.into_iter().flatten().collect() }
    let at = place(edges, degree, size, &known);
    let map: HashMap<&str, (f64, f64)> = on.iter().map(path).zip(at.iter().copied()).collect();
    if let Ok(s) = serde_json::to_string(&(&shape, map)) { let _ = system::write_own(&file(base), s.as_bytes()); }
    at
}
fn mark<'a>(paths: impl Iterator<Item = &'a str>, edges: &[(usize, usize)]) -> String {
    let mut h = DefaultHasher::new();
    (env!("CARGO_PKG_VERSION"), edges).hash(&mut h);
    for p in paths { p.hash(&mut h); }
    format!("{:016x}", h.finish())
}
/// Which pages there are and how they are linked. Most edits leave it as it was, and the picture stands.
pub fn shape(base: &Base, edges: &[(usize, usize)]) -> String { mark(base.pages.iter().map(|p| p.path.as_str()), edges) }

/// The way of d3-force: speeds that fade, links that pull by the smaller degree, far pages pushing as one.
pub fn place(edges: &[(usize, usize)], degree: &[usize], size: &[f64], known: &[Option<(f64, f64)>]) -> Vec<(f64, f64)> {
    let n = degree.len();
    if n == 0 { return vec![] }
    let old = known.iter().flatten().count();
    // Most of the picture is there: only settle what is new.
    let warm = old * 10 >= n * 8;
    let mut near: Vec<Vec<usize>> = vec![vec![]; n];
    for (a, b) in edges { near[*a].push(*b); near[*b].push(*a); }
    let mut at: Vec<(f64, f64)> = (0..n).map(|i| {
        let (r, turn) = (12.0 * (0.5 + i as f64).sqrt(), i as f64 * 2.399_963_229_728_653);
        let spot = (r * turn.cos(), r * turn.sin());
        if !warm { return spot }
        if let Some(p) = known[i] { return p }
        let by: Vec<(f64, f64)> = near[i].iter().filter_map(|j| known[*j]).collect();
        if by.is_empty() { return spot }
        let k = by.len() as f64;
        (by.iter().map(|p| p.0).sum::<f64>() / k + turn.cos() * 9.0, by.iter().map(|p| p.1).sum::<f64>() / k + turn.sin() * 9.0)
    }).collect();
    let mut speed = vec![(0.0, 0.0); n];
    // What is not tied to the main crowd is only pushed away by it: such pages are held closer.
    let main = crowd(&near);
    let hold: Vec<f64> = main.iter().map(|m| if *m { CENTRE } else { CENTRE * 3.2 }).collect();
    let steps = if warm { 90 } else { 320 };
    let mut heat: f64 = if warm { 0.12 } else { 1.0 };
    let cool = 1.0 - 0.001_f64.powf(1.0 / 300.0);
    let (mut tree, mut push) = (Tree::new(degree), vec![(0.0, 0.0); n]);
    for _ in 0..steps {
        heat -= heat * cool;
        for &(a, b) in edges {
            let (mut dx, mut dy) = (at[b].0 + speed[b].0 - at[a].0 - speed[a].0, at[b].1 + speed[b].1 - at[a].1 - speed[a].1);
            if dx == 0.0 && dy == 0.0 { dx = 1e-3; }
            let long = dx.hypot(dy);
            let (da, db) = (degree[a] as f64, degree[b] as f64);
            let want = LINK + size[a] + size[b];
            let pull = (long - want) / long * heat / da.min(db);
            dx *= pull; dy *= pull;
            let share = da / (da + db);
            speed[b].0 -= dx * share; speed[b].1 -= dy * share;
            speed[a].0 += dx * (1.0 - share); speed[a].1 += dy * (1.0 - share);
        }
        tree.fill(&at);
        push.par_iter_mut().enumerate().with_min_len(128).for_each_init(Vec::new, |todo, (i, p)| *p = tree.push(&at, i, todo));
        for i in 0..n {
            speed[i].0 = (speed[i].0 + push[i].0 * heat - at[i].0 * hold[i] * heat) * 0.6;
            speed[i].1 = (speed[i].1 + push[i].1 * heat - at[i].1 * hold[i] * heat) * 0.6;
            at[i].0 += speed[i].0; at[i].1 += speed[i].1;
        }
    }
    for _ in 0..12 { if !apart(&mut at, size) { break } }
    for p in &mut at { p.0 = (p.0 * 10.0).round() / 10.0; p.1 = (p.1 * 10.0).round() / 10.0; }
    at
}

/// The largest set of pages that reach each other.
fn crowd(near: &[Vec<usize>]) -> Vec<bool> {
    let mut of = vec![usize::MAX; near.len()];
    let mut many = vec![];
    for i in 0..near.len() {
        if of[i] != usize::MAX { continue }
        let (mut todo, mut n) = (vec![i], 0);
        of[i] = many.len();
        while let Some(x) = todo.pop() { n += 1; for &j in &near[x] { if of[j] == usize::MAX { of[j] = many.len(); todo.push(j); } } }
        many.push(n);
    }
    let best = (0..many.len()).max_by_key(|c| many[*c]).unwrap_or(0);
    of.into_iter().map(|c| c == best).collect()
}

/// No page covers another. Tells whether any did.
fn apart(at: &mut [(f64, f64)], size: &[f64]) -> bool {
    let cell = size.iter().fold(1.0_f64, |a, b| a.max(*b)) * 2.0 + 2.0;
    let of = |p: (f64, f64)| ((p.0 / cell).floor() as i64, (p.1 / cell).floor() as i64);
    let mut grid: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (i, p) in at.iter().enumerate() { grid.entry(of(*p)).or_default().push(i); }
    let mut any = false;
    for i in 0..at.len() {
        let (cx, cy) = of(at[i]);
        for x in cx - 1..=cx + 1 { for y in cy - 1..=cy + 1 { for &j in grid.get(&(x, y)).into_iter().flatten().filter(|j| **j > i) {
            let (mut dx, dy) = (at[j].0 - at[i].0, at[j].1 - at[i].1);
            let want = size[i] + size[j] + 2.0;
            if dx * dx + dy * dy >= want * want { continue }
            if dx == 0.0 && dy == 0.0 { dx = 0.01; }
            let long = dx.hypot(dy);
            let k = (want - long) / long / 2.0;
            at[i].0 -= dx * k; at[i].1 -= dy * k; at[j].0 += dx * k; at[j].1 += dy * k;
            any = true;
        } } }
    }
    any
}

/// Pages a leaf holds before it is split.
const LEAF: usize = 4;
/// Barnes and Hut: a far crowd pushes as one page in its middle.
struct Tree { nodes: Vec<Node>, mass: Vec<f64> }
#[derive(Clone, Copy, Default)]
struct Node { x: f64, y: f64, half: f64, mass: f64, mx: f64, my: f64, kids: [u32; 4], pages: [u32; LEAF], many: u32, inner: bool }
impl Tree {
    fn new(degree: &[usize]) -> Self { Tree { nodes: vec![], mass: degree.iter().map(|d| Self::mass(*d)).collect() } }
    /// A page with many links needs more room around it.
    fn mass(degree: usize) -> f64 { 1.0 + (degree as f64).sqrt() * 0.22 }
    /// The pages have moved: the same memory is filled anew.
    fn fill(&mut self, at: &[(f64, f64)]) {
        let (mut a, mut b) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
        for p in at { a = (a.0.min(p.0), a.1.min(p.1)); b = (b.0.max(p.0), b.1.max(p.1)); }
        let half = ((b.0 - a.0).max(b.1 - a.1) / 2.0).max(1.0) + 1.0;
        self.nodes.clear();
        self.nodes.push(Node { x: (a.0 + b.0) / 2.0, y: (a.1 + b.1) / 2.0, half, ..Node::default() });
        for i in 0..at.len() { self.add(at, i); }
        for n in &mut self.nodes { if n.mass > 0.0 { n.mx /= n.mass; n.my /= n.mass; } }
    }
    fn add(&mut self, at: &[(f64, f64)], i: usize) {
        let (p, m) = (at[i], self.mass[i]);
        let mut n = 0;
        for depth in 0.. {
            let node = &mut self.nodes[n];
            node.mass += m; node.mx += p.0 * m; node.my += p.1 * m;
            if !node.inner {
                let many = node.many as usize;
                if many < LEAF { node.pages[many] = i as u32; node.many += 1; return }
                // So many at one point are parted by `apart`.
                if depth > 40 { return }
                node.inner = true;
                let pages = node.pages;
                for j in pages {
                    let (q, mj) = (at[j as usize], self.mass[j as usize]);
                    let k = self.kid(n, q);
                    let kid = &mut self.nodes[k];
                    kid.mass += mj; kid.mx += q.0 * mj; kid.my += q.1 * mj;
                    kid.pages[kid.many as usize] = j; kid.many += 1;
                }
            }
            n = self.kid(n, p);
        }
    }
    fn kid(&mut self, n: usize, p: (f64, f64)) -> usize {
        let Node { x, y, half, kids, .. } = self.nodes[n];
        let (right, low) = (p.0 >= x, p.1 >= y);
        let k = usize::from(right) + 2 * usize::from(low);
        if kids[k] != 0 { return kids[k] as usize }
        let h = half / 2.0;
        self.nodes.push(Node { x: x + if right { h } else { -h }, y: y + if low { h } else { -h }, half: h, ..Node::default() });
        self.nodes[n].kids[k] = (self.nodes.len() - 1) as u32;
        self.nodes.len() - 1
    }
    fn push(&self, at: &[(f64, f64)], own: usize, todo: &mut Vec<u32>) -> (f64, f64) {
        let p = at[own];
        let mut out = (0.0, 0.0);
        todo.push(0);
        while let Some(n) = todo.pop() {
            let node = &self.nodes[n as usize];
            if node.inner {
                let (dx, dy) = (node.mx - p.0, node.my - p.1);
                let d = dx * dx + dy * dy;
                if node.half * node.half * 4.0 < NEAR * NEAR * d { let k = PUSH * node.mass / d.max(1.0); out.0 += dx * k; out.1 += dy * k; }
                else { todo.extend(node.kids.iter().filter(|k| **k != 0)); }
                continue
            }
            for &j in &node.pages[..node.many as usize] {
                let j = j as usize;
                if j == own { continue }
                let q = at[j];
                let (mut dx, mut dy) = (q.0 - p.0, q.1 - p.1);
                // Two at one point still part.
                if dx == 0.0 && dy == 0.0 { dx = if j < own { -1e-2 } else { 1e-2 }; dy = 1e-3; }
                let k = PUSH * self.mass[j] / (dx * dx + dy * dy).max(4.0);
                out.0 += dx * k; out.1 += dy * k;
            }
        }
        out
    }
}

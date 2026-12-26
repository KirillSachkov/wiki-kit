//! Search by words in Russian and English: forms of a word are one word, a question need not match whole.
//! There is no index: going through all the texts takes less than an index would cost to keep right.
use crate::base::{Base, Page, Section, plain, within};
use rayon::prelude::*;
use rust_stemmers::{Algorithm, Stemmer};
use rustc_hash::{FxHashMap, FxHashSet};

pub struct Ask<'a> { pub words: &'a str, pub limit: usize, pub aside: bool, pub folder: Option<&'a str> }
pub struct Hit { pub page: usize, pub heading: String, pub line: usize, /// Pieces of the line; `true` is a word that was asked for.
    pub parts: Vec<(String, bool)>, pub score: f64 }
pub struct Hits { pub hits: Vec<Hit>, pub total: usize }

const STOP: &str = "и в во не что он на я с со как а то все она так его но да ты к у же вы за бы по только ее её мне было вот от меня еще ещё нет о из ему теперь когда даже ну ли если уже или ни быть был него до вас нибудь уж вам ведь там потом себя ничего ей может они тут где есть надо ней для мы тебя их чем была сам чтоб без будто чего раз тоже себе под будет ж тогда кто этот того потому этого какой какая какие какое каким каком совсем ним здесь этом один почти мой тем чтобы нее сейчас были куда зачем всех можно при наконец два об другой хоть после над больше тот через эти нас про них кому кого эта это
a an and are as at be but by can did do does for from had has have how i if in into is it its me my no not of on or our should so than that the their them then there these they this to was we were what when where which who why will with would you your";

/// A section and the passage in it.
type Place = (usize, usize, usize);

struct Words { ru: Stemmer, en: Stemmer }
impl Words {
    fn new() -> Self { Words { ru: Stemmer::create(Algorithm::Russian), en: Stemmer::create(Algorithm::English) } }
    fn stem(&self, w: &str) -> String {
        let cyrillic = w.chars().next().is_some_and(|c| ('а'..='я').contains(&c));
        if cyrillic { self.ru.stem(w).into_owned() } else { self.en.stem(w).into_owned() }
    }
}
fn low(c: char) -> char { match c { 'а'..='я' | 'a'..='z' => c, 'ё' | 'Ё' => 'е', c if c.is_ascii() => c.to_ascii_lowercase(), 'А'..='Я' => char::from_u32(c as u32 + 32).unwrap_or(c), c => c.to_lowercase().next().unwrap_or(c) } }
/// The two alphabets first: the table of all the others costs more than the rest of a search.
fn is_letter(c: char) -> bool { matches!(c, 'а'..='я' | 'a'..='z' | 'А'..='Я' | 'A'..='Z' | '0'..='9' | 'ё' | 'Ё') || !c.is_ascii() && c.is_alphanumeric() }
/// Words of a text with their places.
fn tokens(s: &str, each: impl FnMut(&str, usize, usize)) { some(s, |_| true, each); }
/// Only words that begin with a wanted letter are put together. Returns how many there are of all kinds.
fn some(s: &str, wanted: impl Fn(char) -> bool, mut each: impl FnMut(&str, usize, usize)) -> usize {
    let mut word = String::new();
    let (mut from, mut many, mut inside, mut take) = (0, 0, false, false);
    for (i, c) in s.char_indices() {
        if is_letter(c) {
            let c = low(c);
            if !inside { inside = true; from = i; many += 1; take = wanted(c); }
            if take { word.push(c); }
        } else if inside {
            inside = false;
            if take { each(&word, from, i); word.clear(); }
        }
    }
    if inside && take { each(&word, from, s.len()); }
    many
}

struct Term { stem: String, /// The first letters: what does not share them is not stemmed at all.
    head: String, /// The word may be unfinished: the person is still typing it.
    open: Option<String>, near: Option<FxHashSet<String>> }
impl Term {
    fn is(&self, w: &str, words: &Words) -> bool {
        if let Some(near) = &self.near { return near.contains(w) }
        if !w.starts_with(&self.head) { return false }
        if w == self.stem || self.open.as_ref().is_some_and(|o| w.starts_with(o.as_str())) { return true }
        let stem = words.stem(w);
        // объединить and объединяются keep different endings after the stemmer: a long common beginning is one word.
        stem == self.stem || { let (a, b) = if stem.len() < self.stem.len() { (&stem, &self.stem) } else { (&self.stem, &stem) }; a.chars().count() > 5 && b.strip_prefix(a.as_str()).is_some_and(|r| r.chars().count() < 3) }
    }
}
fn terms(q: &str, words: &Words) -> Vec<Term> {
    let stop: FxHashSet<&str> = STOP.split_whitespace().collect();
    let mut all = vec![];
    tokens(q, |w, _, to| all.push((w.to_owned(), to == q.len())));
    let real: Vec<_> = all.iter().filter(|(w, _)| !stop.contains(w.as_str())).cloned().collect();
    let mut out: Vec<Term> = vec![];
    for (w, last) in if real.is_empty() { all } else { real } {
        let stem = words.stem(&w);
        if out.iter().any(|t| t.stem == stem) { continue }
        let head = stem.chars().take(3).collect();
        out.push(Term { open: (last && w.chars().count() > 2).then(|| w.clone()), stem, head, near: None });
    }
    out
}
/// One letter more, less, other, or two that changed places.
fn close(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.len().abs_diff(b.len()) > 1 { return false }
    let head = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let (ra, rb) = (&a[head..], &b[head..]);
    match a.len().cmp(&b.len()) {
        std::cmp::Ordering::Equal => ra.len() < 2 || ra[1..] == rb[1..] || ra[0] == rb[1] && ra[1] == rb[0] && ra[2..] == rb[2..],
        std::cmp::Ordering::Less => ra == &rb[1..],
        std::cmp::Ordering::Greater => &ra[1..] == rb,
    }
}

/// The length of a word and the letters in it: one slip changes two of them at most, so most words are passed over without a look.
struct Sketch { long: usize, letters: u64 }
impl Sketch {
    fn new(w: &str) -> Self { let (mut long, mut letters) = (0, 0); for c in w.chars() { long += 1; letters |= 1 << (c as u32 & 63); } Sketch { long, letters } }
    fn may(&self, other: &Self) -> bool { self.long.abs_diff(other.long) < 2 && (self.letters ^ other.letters).count_ones() < 3 }
}

/// How often each term stands in one passage, with what the place is worth.
struct Counted { page: usize, section: usize, from: usize, to: usize, long: f64, of: Vec<f64> }
/// A list of decisions is one section and many thoughts: paragraphs, points and rows are looked at apart, short ones together.
fn passages(text: &str) -> Vec<(usize, usize)> {
    let mut out = vec![];
    let (mut from, mut at, mut long) = (0, 0, 0);
    for l in text.split_inclusive('\n') {
        let starts = l.trim().is_empty() || l.starts_with(['-', '*', '|', '>']) || l.as_bytes().first().is_some_and(u8::is_ascii_digit);
        if starts && long >= 160 { out.push((from, at)); from = at; long = 0; }
        at += l.len();
        long += l.trim().len();
    }
    if at > from || out.is_empty() { out.push((from, at)); }
    out
}

/// Documents whose name, folder or page has every word, the newest first. No words: all of them.
pub fn documents(base: &Base, q: &str, aside: bool) -> Vec<usize> {
    let words = Words::new();
    let terms = terms(q.trim().trim_end_matches('?'), &words);
    let mut out: Vec<usize> = base.docs.iter().enumerate().filter(|(_, d)| aside || !d.aside).filter(|(_, d)| {
        let mut has = vec![false; terms.len()];
        let mut look = |text: &str| tokens(text, |w, _, _| for (t, has) in terms.iter().zip(&mut has) { *has |= t.is(w, &words); });
        look(&d.path);
        for (i, _, text) in &d.pages { look(text); look(&base.pages[*i].title); }
        has.into_iter().all(|x| x)
    }).map(|(i, _)| i).collect();
    out.sort_by_key(|i| std::cmp::Reverse(base.docs[*i].changed));
    out
}

pub fn search(base: &Base, ask: &Ask) -> Hits {
    let q = ask.words.trim().trim_end_matches('?');
    let words = Words::new();
    let mut terms = terms(q, &words);
    let fits = |p: &Page| (ask.aside || !p.aside) && ask.folder.is_none_or(|f| within(&p.path, f));
    let low_q: String = q.chars().map(low).collect();
    // An address, a path or an identifier is looked for as it is written, in the archive too.
    let exact = q.contains("://") || q.contains('/') || !q.contains(' ') && q.chars().any(|c| c.is_ascii_digit()) && q.contains(['-', '_', '.']);
    if terms.is_empty() { return Hits { hits: vec![], total: 0 } }
    base.texts();

    let count = |terms: &[Term]| -> Vec<Counted> {
        let first: Vec<char> = terms.iter().flat_map(|t| match &t.near { Some(n) => n.iter().filter_map(|w| w.chars().next()).collect(), None => t.head.chars().next().into_iter().collect::<Vec<_>>() }).collect::<FxHashSet<_>>().into_iter().collect();
        base.pages.par_iter().enumerate().filter(|(_, p)| fits(p)).flat_map_iter(|(i, p)| {
            let words = Words::new();
            let mut known: FxHashMap<String, u32> = FxHashMap::default();
            // Which terms a word is; most words of a page stand in it many times.
            let mut add = |text: &str, worth: f64, to: &mut Vec<f64>| -> usize {
                some(text, |c| first.contains(&c), |w, _, _| {
                    let bits = match known.get(w) { Some(b) => *b, None => { let b = terms.iter().take(32).enumerate().fold(0u32, |b, (n, t)| if t.is(w, &words) { b | 1 << n } else { b }); known.insert(w.to_owned(), b); b } };
                    if bits > 0 { for (n, x) in to.iter_mut().enumerate().take(32) { if bits & 1 << n > 0 { *x += worth; } } }
                })
            };
            let mut whole = vec![0.0; terms.len()];
            add(&p.title, 5.0, &mut whole);
            add(&p.path, 2.0, &mut whole);
            if let Some(s) = p.summary.as_ref().or(base.settings.about.get(&p.path)) { add(s, 3.0, &mut whole); }
            let mut out = vec![];
            for (n, s) in p.sections.iter().enumerate() {
                let begin = s.start.max(p.body);
                let text = p.part(begin, s.end);
                let mut head = vec![0.0; terms.len()];
                add(&s.heading, 2.0, &mut head);
                for (k, (from, to)) in passages(text).into_iter().enumerate() {
                    let mut own = vec![0.0; terms.len()];
                    let long = add(&text[from..to], 1.0, &mut own);
                    // The words of a heading alone find its first passage only.
                    if own.iter().any(|x| *x > 0.0) || k == 0 && (n == 0 && whole.iter().any(|x| *x > 0.0) || head.iter().any(|x| *x > 0.0)) {
                        for ((x, w), h) in own.iter_mut().zip(&whole).zip(&head) { *x += w + h; }
                        out.push(Counted { page: i, section: n, from: begin + from, to: begin + to, long: long as f64, of: own });
                    }
                }
            }
            out
        }).collect()
    };
    let mut counted = count(&terms);
    // A word that stands nowhere may be a slip of the finger.
    let lost: Vec<usize> = (0..terms.len()).filter(|n| terms[*n].stem.chars().count() > 3 && counted.iter().all(|c| c.of[*n] == 0.0)).collect();
    if !lost.is_empty() {
        let mut asked = FxHashMap::default();
        tokens(q, |w, _, _| { asked.insert(words.stem(w), w.to_owned()); });
        for n in lost {
            let Some(word) = asked.get(&terms[n].stem) else { continue };
            let (whole, stem) = (Sketch::new(word), Sketch::new(&terms[n].stem));
            let near: FxHashSet<String> = base.pages.par_iter().filter(|p| fits(p)).flat_map_iter(|p| {
                let mut v = FxHashSet::default();
                tokens(p.text(), |w, _, _| { let s = Sketch::new(w); if (s.may(&whole) && close(word, w) || s.may(&stem) && close(&terms[n].stem, w)) && !v.contains(w) { v.insert(w.to_owned()); } });
                v
            }).collect();
            if !near.is_empty() { terms[n].near = Some(near); }
        }
        if terms.iter().any(|t| t.near.is_some()) { counted = count(&terms); }
    }

    // BM25 over passages; a page is worth its best one and a little of the rest.
    let all = counted.len().max(1) as f64;
    let every = base.pages.iter().filter(|p| fits(p)).map(|p| p.text().len() / 300 + 1).sum::<usize>().max(counted.len()).max(1) as f64;
    let mean = counted.iter().map(|c| c.long).sum::<f64>() / all;
    let idf: Vec<f64> = (0..terms.len()).map(|n| { let d = counted.iter().filter(|c| c.of[n] > 0.0).count() as f64; (1.0 + (every - d + 0.5) / (d + 0.5)).ln() }).collect();
    let sum: f64 = idf.iter().sum::<f64>().max(1e-9);
    // A word the base does not have at all is no reason to hide what the others find.
    let there: f64 = (0..terms.len()).filter(|n| counted.iter().any(|c| c.of[*n] > 0.0)).map(|n| idf[n]).sum::<f64>().max(1e-9);
    let mut pages: FxHashMap<usize, (f64, f64, Place, Vec<bool>)> = FxHashMap::default();
    for c in &counted {
        let score: f64 = c.of.iter().zip(&idf).map(|(tf, idf)| idf * tf * 2.2 / (tf + 1.2 * (0.35 + 0.65 * c.long / mean.max(1.0)))).sum();
        let have: f64 = c.of.iter().zip(&idf).filter(|(tf, _)| **tf > 0.0).map(|(_, i)| i).sum::<f64>() / sum;
        let score = score * (0.25 + 0.75 * have * have);
        let e = pages.entry(c.page).or_insert((0.0, 0.0, (c.section, c.from, c.to), vec![false; terms.len()]));
        e.1 += score;
        if score > e.0 { e.0 = score; e.2 = (c.section, c.from, c.to); }
        for (b, tf) in e.3.iter_mut().zip(&c.of) { *b |= *tf > 0.0; }
    }
    let mut ranked: Vec<(usize, f64, Place)> = pages.into_iter().filter_map(|(i, (best, sum_, section, have))| {
        let p = &base.pages[i];
        let part = have.iter().zip(&idf).filter(|(h, _)| **h).map(|(_, i)| i).sum::<f64>() / sum;
        // One common word out of five is a coincidence.
        if part * sum / there < 0.3 { return None }
        let title: String = p.title.chars().map(low).collect();
        let mut score = best + 0.08 * (sum_ - best).min(best * 4.0);
        score *= 0.5 + 0.5 * part;
        if title == low_q || p.path.to_lowercase() == low_q { score *= 3.0 } else if low_q.contains(' ') && have.iter().all(|h| *h) && find(p.text(), &low_q).is_some() { score *= 1.4 }
        if p.aside { score *= 0.6 }
        // The table of contents names everything.
        if base.settings.index.as_ref().map_or("index.md", |x| x.file.as_str()) == p.path { score *= 0.3 }
        Some((i, score, section))
    }).collect();
    if exact {
        let raw = q.to_lowercase();
        let whole = |i: usize| ask.folder.is_none_or(|f| within(&base.pages[i].path, f));
        let found: Vec<(usize, f64, Place)> = base.pages.par_iter().enumerate().filter(|(i, _)| whole(*i)).filter_map(|(i, p)| {
            if p.path.to_lowercase().contains(&raw) || crate::base::stem(&p.path).to_lowercase() == raw { return Some((i, 2e6, (0, p.body, p.text().len()))) }
            let at = find(p.text(), &low_q)?;
            Some((i, if at < p.body.max(400) { 1.5e6 } else { 1e6 }, { let n = p.sections.iter().rposition(|s| s.start <= at).unwrap_or(0); (n, p.sections[n].start, p.sections[n].end) }))
        }).collect();
        if !found.is_empty() { ranked = found; }
    }
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| base.pages[a.0].path.cmp(&base.pages[b.0].path)));
    let total = ranked.len();
    let hits = ranked.into_iter().take(ask.limit).map(|(i, score, (section, from, to))| {
        let p = &base.pages[i];
        let (heading, line, parts) = passage(p, &p.sections[section], (from, to), &terms, &words, exact.then_some(low_q.as_str()));
        Hit { page: i, heading, line, parts, score }
    }).collect();
    Hits { hits, total }
}
fn find(text: &str, low_q: &str) -> Option<usize> {
    let first = low_q.chars().next()?;
    text.char_indices().find(|(i, c)| low(*c) == first && { let mut t = text[*i..].chars().map(low); low_q.chars().all(|q| t.next() == Some(q)) }).map(|(i, _)| i)
}

/// The line that says most of what was asked, cut around the first word of it.
fn passage(p: &Page, s: &Section, (from, to): (usize, usize), terms: &[Term], words: &Words, exact: Option<&str>) -> (String, usize, Vec<(String, bool)>) {
    let look = |line: &str| {
        let (mut marks, mut have) = (vec![], 0u32);
        if let Some(q) = exact { if let Some(at) = find(line, q) { let to = line[at..].char_indices().nth(q.chars().count()).map_or(line.len(), |(i, _)| at + i); marks.push((at, to)); have = 1; } }
        else { tokens(line, |w, a, b| for (i, t) in terms.iter().enumerate() { if t.is(w, words) { if i < 32 { have |= 1 << i; } marks.push((a, b)); break } }); }
        (marks, have.count_ones() as usize)
    };
    let mut best: Option<(usize, usize, &str)> = None;
    let start = from.max(p.body);
    for (n, line) in p.part(start, to).lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let worth = look(line).1 * 4 + usize::from(!line.starts_with('#'));
        if best.is_none_or(|b| worth > b.0) { best = Some((worth, n, line)); }
    }
    let first = p.part(0, start).matches('\n').count() + 1;
    let Some((_, n, raw)) = best else { return (s.heading.clone(), s.line, vec![(p.lead.chars().take(200).collect(), false)]) };
    // An address may stand only in the part a reader does not see.
    let clean = plain(raw);
    let line = if clean.is_empty() || exact.is_some() && look(&clean).1 == 0 { raw } else { &clean };
    let marks = look(line).0;
    let from = marks.first().map_or(0, |m| m.0);
    let from = if from < 90 { 0 } else { line[..from].char_indices().rev().nth(45).map_or(0, |(i, _)| line[i..].find(' ').map_or(i, |x| i + x + 1)) };
    let to = line[from..].char_indices().nth(220).map_or(line.len(), |(i, _)| from + i);
    let mut parts = vec![];
    if from > 0 { parts.push(("… ".to_owned(), false)); }
    let mut at = from;
    for (a, b) in marks.into_iter().filter(|(a, b)| *a >= from && *b <= to) {
        if a < at { continue }
        if a > at { parts.push((line[at..a].to_owned(), false)); }
        parts.push((line[a..b].to_owned(), true));
        at = b;
    }
    if at < to { parts.push((line[at..to].to_owned(), false)); }
    if to < line.len() { parts.push((" …".to_owned(), false)); }
    (s.heading.clone(), first + n, parts)
}

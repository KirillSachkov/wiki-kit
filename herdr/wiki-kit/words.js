// Both languages stand side by side, as in the program itself.
import place from './place.js';

const ru = place.lang === 'ru';
export const L = (en, r) => (ru ? r : en);
// 1 page, 2 pages; 1 страница, 2 страницы, 5 страниц.
export const count = (n, [one, many], [ru1, ru2, ru5]) => {
  const d = n % 10;
  const teen = n % 100 > 10 && n % 100 < 20;
  return `${n} ${ru ? (teen || d === 0 || d > 4 ? ru5 : d === 1 ? ru1 : ru2) : n === 1 ? one : many}`;
};
export const pagesText = n => count(n, ['page', 'pages'], ['страница', 'страницы', 'страниц']);
export const linksText = n => count(n, ['link', 'links'], ['связь', 'связи', 'связей']);
export const sizeText = ([n, unit]) => `${String(n).replace('.', L('.', ','))} ${{ B: L('B', 'Б'), KB: L('KB', 'КБ'), MB: L('MB', 'МБ') }[unit]}`;
export const agoText = ([n, unit]) => (unit === 'now' ? L('just now', 'сейчас') : L(`${n} ${{ min: 'min', hour: 'h', day: 'd', month: 'mo' }[unit]} ago`, `${n} ${{ min: 'мин', hour: 'ч', day: 'дн', month: 'мес' }[unit]} назад`));

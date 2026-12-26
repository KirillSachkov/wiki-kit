// A made-up knowledge base of a small shop, to try things on and to take pictures of: node tests/seed.mjs <folder> [pages] [ru]
import fs from 'node:fs';
import path from 'node:path';

const [to, many = '400', lang = 'en'] = process.argv.slice(2);
const ru = lang === 'ru';
let seed = 7;
const rnd = n => (seed = (seed * 16807) % 2147483647) % n;
const pick = l => l[rnd(l.length)];
const write = (p, s) => {
  fs.mkdirSync(path.dirname(path.join(to, p)), { recursive: true });
  fs.writeFileSync(path.join(to, p), s);
};
const T = ru
  ? { topics: ['Доставка', 'Оплата', 'Возвраты', 'Поиск по сайту', 'Письма покупателям', 'Каталог', 'Отзывы', 'Скидки', 'Склад', 'Аналитика', 'Поддержка', 'Главная страница'], note: 'Заметка', source: 'Источник', about: 'О чём страница', dec: 'Решения', now: 'Сейчас', people: 'Люди', places: 'Где что находится', ideas: 'Идеи', concl: 'Выводы', src: 'Источники', index: 'База знаний магазина' }
  : { topics: ['Delivery', 'Payments', 'Returns', 'Site search', 'Emails to customers', 'Catalogue', 'Reviews', 'Discounts', 'Warehouse', 'Analytics', 'Support', 'Home page'], note: 'Note', source: 'Source', about: 'What this page is about', dec: 'Decisions', now: 'Now', people: 'People', places: 'Where things are', ideas: 'Ideas', concl: 'Conclusions', src: 'Sources', index: 'Knowledge base of the shop' };
const lines = ru
  ? ['Покупатели чаще завершают заказ, когда срок доставки виден до корзины.', 'Письмо о заказе открывают в первые десять минут.', 'Фильтр по размеру нужен раньше фильтра по цене.', 'Длинная форма оплаты теряет каждого пятого.', 'Отзывы с фотографией читают вдвое дольше.', 'Возврат без звонка в поддержку снижает нагрузку на неё.', 'Скидка на второй товар работает лучше общей.']
  : ['Customers finish an order more often when the delivery date is seen before the cart.', 'The email about an order is opened within ten minutes.', 'A filter by size is needed before a filter by price.', 'A long payment form loses one in five.', 'Reviews with a photo are read twice as long.', 'A return without a call takes work off support.', 'A discount on the second item works better than a general one.'];
const all = Math.max(40, Number(many));
const notes = [];
const sources = [];
const topics = T.topics.map((name, i) => ({ name, file: `topics/${name.toLowerCase().replaceAll(' ', '-')}.md`, i, notes: [] }));
for (let n = 1; n <= Math.floor(all * 0.28); n++) notes.push({ id: `N-${String(n).padStart(3, '0')}`, topic: topics[Math.min(rnd(12), rnd(12))] });
for (let n = 1; n <= all - notes.length - 24; n++) sources.push({ id: `S-${String(n).padStart(3, '0')}`, by: [] });
for (const n of notes) {
  n.topic.notes.push(n);
  n.src = [...new Set(Array.from({ length: 1 + rnd(7) }, () => pick(sources)))];
  n.src.forEach(s => s.by.push(n));
  n.title = `${n.topic.name}: ${pick(lines).split(' ').slice(0, 5).join(' ')}`;
}
for (const n of notes) write(`research/notes/${n.id}.md`, `# ${n.title}\n\n${pick(lines)} [${n.topic.name}](../../${n.topic.file})\n\n## ${T.concl}\n\n- **${pick(lines)}** ${n.src.map(s => `[${s.id}](../sources/${s.id}.md)`).join(', ')}\n- ${pick(lines)}${rnd(3) ? '' : ` [[${pick(notes).id}]]`}\n`);
for (const s of sources) write(`research/sources/${s.id}.md`, `# ${T.source} ${s.id.slice(2)}: ${pick(lines).split(' ').slice(0, 4).join(' ')}\n\n${pick(lines)}\n\n${s.by.length ? s.by.slice(0, 2).map(n => `[${n.title}](../notes/${n.id}.md)`).join(' · ') : `[${T.index}](../../index.md)`}\n`);
for (const t of topics) write(t.file, `# ${t.name}\n\n${pick(lines)} ${ru ? 'Проверено' : 'Checked'} 2026-12-20.\n\n## ${T.concl}\n\n${t.notes.slice(0, 12).map(n => `- **${pick(lines)}** [${n.id}](../research/notes/${n.id}.md)`).join('\n')}\n\n| ${T.source} | ${T.note} |\n| --- | --- |\n${t.notes.slice(0, 5).map(n => `| ${n.src[0].id} | [${n.title}](../research/notes/${n.id}.md) |`).join('\n')}\n\n## ${T.src}\n\n${[...new Set(t.notes.flatMap(n => n.src))].slice(0, 9).map(s => `[${s.id}](../research/sources/${s.id}.md)`).join(' · ')}\n\n${ru ? 'Рядом' : 'See also'}: [${topics[(t.i + 1) % 12].name}](${path.basename(topics[(t.i + 1) % 12].file)}), [${topics[(t.i + 5) % 12].name}](${path.basename(topics[(t.i + 5) % 12].file)}).\n`);
const choices = ru
  ? ['Доставку показываем до корзины.', 'Письма отправляем со своего сервера.', 'Оплата – одной страницей.', 'Каталог делим по назначению, а не по брендам.']
  : ['The delivery date stands before the cart.', 'Emails go from our own server.', 'Payment is one page.', 'The catalogue is parted by purpose, not by brand.'];
write('me/decisions.md', `# ${T.dec}\n\n${choices.map((c, i) => `- **${c}** ${pick(lines)} 2026-12-${10 + i}. [${topics[i].name}](../${topics[i].file})`).join('\n')}\n`);
write('me/now.md', `# ${T.now}\n\n${ru ? 'Главное до конца месяца' : 'What matters this month'}: [${topics[0].name}](../${topics[0].file}), [${topics[1].name}](../${topics[1].file}). [${T.dec}](decisions.md)\n`);
write('people.md', `# ${T.people}\n\n- **Anna** – ${ru ? 'склад и доставка' : 'warehouse and delivery'}. [${topics[8].name}](${topics[8].file})\n- **Max** – ${ru ? 'поддержка' : 'support'}. [${topics[10].name}](${topics[10].file})\n`);
write('places.md', `# ${T.places}\n\n| ${ru ? 'Что' : 'What'} | ${ru ? 'Где' : 'Where'} |\n| --- | --- |\n| ${ru ? 'Сайт' : 'Site'} | \`shop.example\` |\n| ${ru ? 'Почтовый сервер' : 'Mail server'} | \`mail.shop.example\` |\n\n[${T.people}](people.md)\n`);
write('ideas.md', `# ${T.ideas}\n\n${choices.slice(0, 3).map((c, i) => `## ${topics[i + 4].name}\n\n${pick(lines)} [${topics[i + 4].name}](${topics[i + 4].file})`).join('\n\n')}\n`);
write('index.md', `# ${T.index}\n\n${[...topics.map(t => [t.name, t.file]), [T.dec, 'me/decisions.md'], [T.now, 'me/now.md'], [T.people, 'people.md'], [T.places, 'places.md'], [T.ideas, 'ideas.md']].map(([n, f]) => `- [${n}](${f})`).join('\n')}\n`);
write('documents/office.md', ru
  ? `# Аренда офиса\n\n[Договор · PDF](attachments/office/договор-аренды-2026.pdf) · [График платежей · CSV](attachments/office/платежи.csv)\n\nДо 31.05.2027, продлить можно за месяц. Сверено 2026-12-20. [${T.places}](../places.md)\n\n## Для оплаты\n\n\`\`\`text\nПолучатель: ООО «Дом на набережной»\nСчёт: 0000 0000 0000 0000\n\`\`\`\n\n| Месяц | Сумма |\n| --- | --- |\n| Январь | 90 000 |\n| Февраль | 90 000 |\n`
  : `# Rent of the office\n\n[The contract · PDF](attachments/office/rent-contract-2026.pdf) · [Payments · CSV](attachments/office/payments.csv)\n\nUntil 2027-05-31, a month's notice to prolong. Checked 2026-12-20. [${T.places}](../places.md)\n\n## To pay\n\n\`\`\`text\nTo: House on the Quay\nAccount: 0000 0000 0000 0000\n\`\`\`\n\n| Month | Sum |\n| --- | --- |\n| January | 900 |\n| February | 900 |\n`);
// The smallest PDF with a word in it.
const pdf = () => {
  const text = 'BT /F1 24 Tf 60 700 Td (Rent contract 2026) Tj ET';
  const parts = ['<</Type/Catalog/Pages 2 0 R>>', '<</Type/Pages/Kids[3 0 R]/Count 1>>', '<</Type/Page/Parent 2 0 R/MediaBox[0 0 595 842]/Contents 4 0 R/Resources<</Font<</F1 5 0 R>>>>>>', `<</Length ${text.length}>>stream\n${text}\nendstream`, '<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>'];
  let out = '%PDF-1.4\n';
  const at = parts.map((p, i) => {
    const from = out.length;
    out += `${i + 1} 0 obj${p}endobj\n`;
    return from;
  });
  return `${out}xref\n0 6\n0000000000 65535 f \n${at.map(n => `${String(n).padStart(10, '0')} 00000 n \n`).join('')}trailer<</Size 6/Root 1 0 R>>\nstartxref\n${out.length}\n%%EOF\n`;
};
write(`documents/attachments/office/${ru ? 'договор-аренды-2026' : 'rent-contract-2026'}.pdf`, pdf());
write(`documents/attachments/office/${ru ? 'платежи' : 'payments'}.csv`, ru ? 'Месяц,Сумма\nЯнварь,90000\nФевраль,90000\n' : 'Month,Sum\nJanuary,900\nFebruary,900\n');
write('wiki.json', `${JSON.stringify({ title: ru ? 'Магазин' : 'Shop', aside: ['research/sources'] }, null, 2)}\n`);

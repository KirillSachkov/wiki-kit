// What the tab and the window are made of.
import { div, svg } from 'gpui-kit';
import { h_flex, v_flex } from 'gpui-base';
import { settings, shared } from 'herdr';

const OURS = ['book', 'graph', 'open', 'globe', 'comet', 'expand'];
export const FONT = () => shared('kit.font')?.ui ?? 'Geist';
export const zoom = () => settings()?.zoom || 1;
// Where the pointer is in the element that heard of it, in the pixels we write.
export const inside = e => (e.local_position ? [e.local_position.x / zoom(), e.local_position.y / zoom()] : null);
export const icon = (name, size = 14, color) => {
  const el = svg(`mods/${OURS.includes(name) ? 'wiki-kit' : 'workspace-chrome'}/${name}.svg`).size(size).flex_none();
  return color ? el.text_color(color) : el;
};
export const spinner = (size = 13) => icon('comet', size).spin(1300);
// The press must not go on to what stands under the button.
export const still = el => el.on_mouse_down('left', (_e, cx) => cx.stop_propagation());
export const pressed = press => (_e, cx) => {
  cx.stop_propagation();
  press(cx);
  cx.notify();
};
export const dot = (color, size = 8) => div().size(size).flex_none().rounded(size / 2).bg(color);

export const iconButton = (t, id, glyph, label, press, { size = 14, on = false } = {}) =>
  still(h_flex().id(id).size(26).flex_none().items_center().justify_center().rounded(6).text_color(on ? t.foreground : t.dim).cursor_pointer()).when(on, x => x.bg(t.selected))
    .hover(s => s.bg(t.hover).text_color(t.foreground)).active(s => s.opacity(0.6))
    .tooltip(label).accessibility_label(label).on_click(pressed(press)).child(icon(glyph, size));
export const button = (t, id, label, press, { main = false, glyph = null } = {}) =>
  still(h_flex().id(id).h(28).px(11).gap(6).flex_none().items_center().rounded(7).text_size(12.5).border_1().cursor_pointer())
    .border_color(main ? t.solid : t.border).text_color(main ? t.solid_foreground : t.foreground).when(main, x => x.bg(t.solid).font_medium())
    .hover(s => (main ? s.opacity(0.86) : s.bg(t.hover))).active(s => s.opacity(0.65)).on_click(pressed(press))
    .children(glyph ? [icon(glyph, 13)] : []).child(label);
export const tab = (t, id, label, on, press, n = null) =>
  still(h_flex().id(id).h(36).gap(5).flex_none().items_center().border_b(2).border_color(on ? t.foreground : '#00000000').text_color(on ? t.foreground : t.muted).cursor_pointer()).when(on, x => x.font_medium())
    .hover(s => s.text_color(t.foreground)).on_click(pressed(press)).child(label).children(n ? [div().text_size(12).text_color(t.working).child(String(n))] : []);
export const empty = (t, text) => div().px(16).py(14).text_size(12.5).line_height('19px').text_color(t.dim).child(text);
export const caption = (t, text) => h_flex().h(34).pl(16).pr(12).items_center().child(div().flex_1().min_w(0).truncate().text_size(11).font_semibold().text_color(t.muted).child(text.toUpperCase()));
// A line of a list: a mark, a name, a few words under it. In a list drawn as it is scrolled the press belongs to the list.
export const row = (t, id, { mark, name, sub, side, press, on = false }) =>
  h_flex().id(id).min_h(sub ? 44 : 30).mx(6).px(10).gap(10).items_center().rounded(7).when(on, x => x.bg(t.selected)).cursor_pointer().hover(s => s.bg(t.hover)).active(s => s.bg(t.selected)).when(Boolean(press), x => x.on_click(pressed(press)))
    .children(mark ? [mark] : [])
    .child(v_flex().flex_1().min_w(0).gap(1).child(div().w_full().truncate().child(name)).children(sub ? [div().w_full().truncate().text_size(12).text_color(t.muted).child(sub)] : []))
    .children(side ? [side] : []);
// The shape of what is still being read.
export const bones = (t, n) =>
  v_flex().loop('opacity', { from: 0.45, to: 1, period: 1200 }).children(Array.from({ length: n }, (_, i) => h_flex().h(32).px(16).child(div().w([150, 210, 170, 130][i % 4]).h(9).rounded(4).bg(t.selected))));

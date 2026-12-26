// The knowledge base in Herdr: a tab beside Files and Changes, and its graph over the whole window (props.role).
// The program wiki-kit answers what is asked (src/ask.rs); herdr-kit takes requests to open a file or to write into the message field
// (its docs/architecture.md, "Tabs of other mods"). model.js knows what an answer means, store.js keeps it for the tab and the window.
import { View } from 'gpui-kit';
import { props } from 'herdr';
import { Graph } from './graph.js';
import { Panel } from './panel.js';

export default class WikiKit extends View {
  init(_props, cx) {
    this.part = props()?.role ? new Graph(cx, { over: props().overlay, page: props().page }) : new Panel(cx);
  }
  render(cx) {
    return this.part.draw(cx);
  }
}

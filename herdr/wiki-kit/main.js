// The knowledge base in Herdr: a tab beside Files and Changes, and the window with the graph (props.role).
// The program wiki-kit answers what is asked (src/ask.rs); herdr-kit takes requests to open a file or to write into the message field
// (its docs/architecture.md, "Tabs of other mods"). model.js knows what an answer means, store.js keeps it for the tab and the window.
import { View } from 'gpui-kit';
import { props } from 'herdr';
import { Panel } from './panel.js';
import { Window } from './window.js';

export default class WikiKit extends View {
  init(_props, cx) {
    this.part = props()?.role ? new Window(props(), cx) : new Panel(cx);
  }
  render(cx) {
    return this.part.draw(cx);
  }
}

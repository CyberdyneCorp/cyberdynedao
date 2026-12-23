# What is React and why does it exist?

Before React, interactive pages were built by **manually updating the
DOM**: find an element, change its text, add a class, remove a child.
As apps grew, keeping the page in sync with the data became the main
source of bugs - every piece of code could touch every part of the page.

React's core idea is **declarative UI**: you do not describe *how* to
update the page, you describe *what the page should look like* for a
given data. When the data changes, React re-renders your description and
updates only the parts of the real DOM that actually changed.

```jsx
// Imperative (without React): how to change the page
const el = document.querySelector("#count");
el.textContent = String(count);

// Declarative (React): what the page is
function Counter({ count }) {
  return <p id="count">{count}</p>;
}
```

Three concepts carry the whole library:

- **Components** - reusable functions that return markup. An app is a
  tree of components, like HTML is a tree of tags.
- **Props** - the inputs a component receives from its parent.
- **State** - data owned by a component that can change over time; when
  it changes, React re-renders that component.

The flow is always the same one-way loop: **state changes cause a
render, the render produces the UI, the UI fires events, events change
state**.

```mermaid
graph LR
    S["State"] --> R["Render"]
    R --> U["UI on screen"]
    U --> E["User event"]
    E --> S
```

The one thing to remember: in React you never edit the page - you change
the data, and the page follows.

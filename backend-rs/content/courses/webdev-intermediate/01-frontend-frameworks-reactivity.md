# Frontend frameworks & reactivity

Updating the DOM by hand (Basics course) collapses under real app complexity. The
fix that won: **component-based frameworks** built on **reactivity** — you
describe the UI as a function of **state**, and the framework updates the DOM when
state changes.

**Components** are reusable, self-contained UI pieces (a button, a card, a whole
page) with their own markup, style, and logic — composed into a tree:

```jsx
// React-style component
function Counter() {
  const [count, setCount] = useState(0);          // reactive state
  return <button onClick={() => setCount(count + 1)}>Clicked {count}</button>;
}
```

```svelte
<!-- Svelte: reactivity built into the language -->
<script> let count = 0; </script>
<button on:click={() => count++}>Clicked {count}</button>
```

**Reactivity** is the core idea: when `count` changes, *only the parts of the DOM
that depend on it* re-render — you never write `document.querySelector(...)`. How
frameworks track those dependencies differs:

- **React** — a **Virtual DOM**: re-run the component, diff a lightweight tree
  against the previous one, and patch only the differences. Explicit `useState`.
- **Svelte** — a **compiler** that, at build time, generates precise DOM-updating
  code (no virtual DOM, tiny runtime).
- **Vue/Solid/Signals** — fine-grained **signals** that track exactly which UI
  depends on which value.

Shared concepts across all of them: **props** (data passed parent → child),
**state** (data a component owns), **one-way data flow** (data down, events up),
and a **component lifecycle** (mount/update/unmount). Learn these *ideas* and any
framework is a syntax change.

Frameworks also bring **client-side routing** (swap views without reloads),
**conditional/list rendering**, and an ecosystem of tooling. The win is
**declarative UI**: you say *what* the UI should look like for a given state, and
the framework handles the imperative DOM work — far less error-prone than manual
updates. Managing **state** as it grows is the next challenge.

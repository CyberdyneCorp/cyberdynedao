# What is Svelte and why a compiler?

Frameworks like React ship a **runtime**: a library that lives in the
browser, holds a virtual DOM, and diffs it on every change to decide what
to update. Svelte took a different bet: since your components are known
at build time, a **compiler** can figure out exactly which DOM node each
piece of state touches - and generate code that updates only that.

```svelte
<script>
  let count = $state(0);
</script>

<button onclick={() => count++}>
  Clicked {count} times
</button>
```

That is a complete, working component. Notice what is missing: no
`setCount`, no re-render of the whole component - `count++` just works,
because the compiler saw that `{count}` in the markup depends on `count`
and wired a direct update.

What the compiler approach buys you:

- **Less boilerplate.** State is a variable; changing it is an
  assignment.
- **Small bundles.** There is no framework runtime to ship - your
  compiled components are the app.
- **Surgical updates.** No virtual DOM diffing: changed state updates
  the exact text node or attribute that uses it.

The mental model is the same one-way loop as any modern UI framework -
only the machinery underneath differs:

```mermaid
graph LR
    SRC["Svelte component source"] --> CP["Compiler at build time"]
    CP --> JS["Plain JavaScript output"]
    JS --> DOM["Direct DOM updates"]
    ST["State assignment"] --> JS
```

The one thing to remember: in Svelte, the framework disappears at build
time - you write declarative components, the browser receives plain,
targeted JavaScript.

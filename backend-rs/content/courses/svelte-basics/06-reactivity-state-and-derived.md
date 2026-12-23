# Reactivity — $state and $derived

Runes are Svelte's reactivity primitives - compiler keywords that start
with `$`. The two you will use constantly:

**`$state`** declares reactive data. Assign to it and every place that
uses it updates:

```svelte
<script>
  let count = $state(0);
  let todos = $state([]);

  function addTodo(text) {
    todos.push({ id: Date.now(), text, done: false });
  }
</script>
```

Note the contrast with other frameworks: `todos.push(...)` **just
works**. `$state` wraps objects and arrays in a deep reactive proxy, so
mutations are tracked - no spread-and-replace ceremony required.

**`$derived`** declares data computed from other state. It re-computes
automatically when its dependencies change:

```svelte
<script>
  let todos = $state([]);
  let remaining = $derived(todos.filter((t) => !t.done).length);
</script>

<p>{remaining} tasks remaining</p>
```

The rules:

- **Declare state with `$state`, change it with plain assignments and
  mutations.** The compiler tracks reads and writes.
- **Never store what you can derive.** `remaining` is not a second piece
  of state to keep in sync - it is a formula that stays correct by
  construction.
- **`$derived` is read-only.** Assigning to it is an error; change the
  state it derives from.
- Runes exist at compile time - you do not import them; they are part of
  the language inside `.svelte` (and `.svelte.js`/`.svelte.ts`) files.

```mermaid
graph LR
    S["todos state"] --> D["remaining derived"]
    S --> M["List markup"]
    D --> P["Counter markup"]
    A["Assignment or mutation"] --> S
```

State is what you own; derived is what follows from it; the markup
follows both - automatically.

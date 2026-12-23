# Logic in markup — if and each blocks

Svelte markup has **logic blocks** - template syntax for the two things
every UI does: show things conditionally and render lists.

**Conditions** use `{#if}` / `{:else if}` / `{:else}`:

```svelte
<script>
  let { messages, loading } = $props();
</script>

{#if loading}
  <p>Loading...</p>
{:else if messages.length === 0}
  <p>No messages.</p>
{:else}
  <ul>...</ul>
{/if}
```

Read the delimiters once and you know them all: `#` opens a block, `:`
continues it, `/` closes it.

**Lists** use `{#each}` with a **key in parentheses** so Svelte can track
items across reorders, inserts and deletes:

```svelte
<script>
  let todos = $state([
    { id: 1, text: "Learn blocks", done: true },
    { id: 2, text: "Build an app", done: false },
  ]);
</script>

<ul>
  {#each todos as todo (todo.id)}
    <li class:done={todo.done}>{todo.text}</li>
  {:else}
    <li>Nothing to do!</li>
  {/each}
</ul>
```

Two details worth noticing:

- **`(todo.id)` is the key.** Without it, Svelte matches items by
  position - reorder the array and per-row state (like a focused input)
  sticks to the wrong row. Use the data's own id, not the index.
- **`{:else}` on an each block** renders when the list is empty - the
  empty state lives right next to the list, no separate condition.
- **`class:done={todo.done}`** toggles a CSS class from a boolean - a
  tiny directive you will use constantly.

```mermaid
graph TD
    D["Data"] --> IFB["if block chooses a branch"]
    D --> EB["each block with key per item"]
    EB --> LI["List items tracked by id"]
    EB --> EMP["else branch when empty"]
```

Conditions choose a branch, each-blocks map data to rows, and keys give
rows identity - dynamic rendering in three delimiters.

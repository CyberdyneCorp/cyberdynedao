# Composition — lifting state up

When two components need the **same data** - a form that adds todos and
a list that shows them - the state moves to their closest common parent,
which passes **values down and callbacks up**. The same tiny todo app as
the React course, in Svelte:

```svelte
<!-- TodoInput.svelte -->
<script>
  let { onAdd } = $props();
  let text = $state("");
</script>

<form
  onsubmit={(e) => {
    e.preventDefault();
    if (text.trim() === "") return;
    onAdd(text);
    text = "";
  }}
>
  <input bind:value={text} />
  <button>Add</button>
</form>
```

```svelte
<!-- TodoList.svelte -->
<script>
  let { todos, onToggle } = $props();
</script>

<ul>
  {#each todos as t (t.id)}
    <li onclick={() => onToggle(t.id)} class:done={t.done}>
      {t.text}
    </li>
  {/each}
</ul>
```

```svelte
<!-- TodoApp.svelte -->
<script>
  import TodoInput from "./TodoInput.svelte";
  import TodoList from "./TodoList.svelte";

  let todos = $state([]);
  let remaining = $derived(todos.filter((t) => !t.done).length);

  function addTodo(text) {
    todos.push({ id: Date.now(), text, done: false });
  }
  function toggleTodo(id) {
    const todo = todos.find((t) => t.id === id);
    if (todo) todo.done = !todo.done;
  }
</script>

<main>
  <TodoInput onAdd={addTodo} />
  <TodoList {todos} onToggle={toggleTodo} />
  <p>{remaining} remaining</p>
</main>
```

The shape to internalize:

- **One owner.** `TodoApp` holds `todos`; the input and list stay simple
  and reusable because they own nothing shared.
- **Values down, callbacks up.** Children receive `todos` and call
  `onAdd`/`onToggle`; they never edit shared data themselves.
- **Mutations are fine here** - `todos.push(...)` and `todo.done = !todo.done`
  work because `$state` is deeply reactive. Notice also the `{todos}`
  shorthand for `todos={todos}`.
- **Derived stays derived.** `remaining` is a formula, not a second
  state.

```mermaid
graph TD
    APP["TodoApp owns todos state"] --> IN["TodoInput"]
    APP --> LI["TodoList"]
    APP --> CT["remaining derived"]
    IN -- "onAdd text" --> APP
    LI -- "onToggle id" --> APP
```

Find who needs the data, put the state one level above them, hand values
down and callbacks up - the universal shape of component apps.

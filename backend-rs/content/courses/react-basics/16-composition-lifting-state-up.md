# Composition — lifting state up

Sooner or later two components need the **same data**: a search box and
the list it filters, a form and the summary next to it. The React answer
is always the same - **lift the state up** to the closest common parent
and pass it down as props.

A tiny, complete todo app shows the whole pattern:

```jsx
import { useState } from "react";

function TodoInput({ onAdd }) {
  const [text, setText] = useState("");
  return (
    <form
      onSubmit={(e) => {
        e.preventDefault();
        if (text.trim() === "") return;
        onAdd(text);
        setText("");
      }}
    >
      <input value={text} onChange={(e) => setText(e.target.value)} />
      <button>Add</button>
    </form>
  );
}

function TodoList({ todos, onToggle }) {
  return (
    <ul>
      {todos.map((t) => (
        <li key={t.id} onClick={() => onToggle(t.id)}>
          {t.done ? <s>{t.text}</s> : t.text}
        </li>
      ))}
    </ul>
  );
}

function TodoApp() {
  const [todos, setTodos] = useState([]);

  function addTodo(text) {
    setTodos([...todos, { id: Date.now(), text, done: false }]);
  }
  function toggleTodo(id) {
    setTodos(todos.map((t) => (t.id === id ? { ...t, done: !t.done } : t)));
  }

  return (
    <main>
      <TodoInput onAdd={addTodo} />
      <TodoList todos={todos} onToggle={toggleTodo} />
      <p>{todos.filter((t) => !t.done).length} remaining</p>
    </main>
  );
}
```

Read the shape of it:

- **State lives in one place** - `TodoApp` owns `todos`. The input and
  the list are simple and reusable because they own nothing shared.
- **Data flows down** as props (`todos`), **events flow up** as callback
  props (`onAdd`, `onToggle`). A child never edits shared data - it asks
  the owner to.
- **Derived values are computed, not stored**: the remaining count is a
  `filter().length` during render, not a second piece of state to keep
  in sync.

```mermaid
graph TD
    APP["TodoApp owns todos state"] --> IN["TodoInput"]
    APP --> LI["TodoList"]
    APP --> CT["Remaining count derived"]
    IN -- "onAdd text" --> APP
    LI -- "onToggle id" --> APP
```

This is 90% of structuring a React app: find who needs the data, put the
state one level above them, hand values down and callbacks up.

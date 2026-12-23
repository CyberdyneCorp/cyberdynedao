# Rendering lists and conditions

Real UIs are mostly lists of things that appear and disappear. In React
both are plain JavaScript - no special template syntax.

**Lists** are `array.map()` returning elements. Each element needs a
**stable `key`** so React can tell items apart between renders:

```jsx
function TodoList({ todos }) {
  return (
    <ul>
      {todos.map((todo) => (
        <li key={todo.id}>{todo.text}</li>
      ))}
    </ul>
  );
}
```

Why `key={todo.id}` and **not** `key={index}`? If the array is
reordered, filtered or has items inserted, indexes shift - React then
matches the wrong items, and state attached to rows (like a checked
checkbox) sticks to the wrong row. Use the data's own id.

**Conditions** are ordinary expressions:

```jsx
function Inbox({ messages, loading }) {
  if (loading) return <Spinner />;           // early return

  return (
    <div>
      {messages.length === 0 && <p>No messages.</p>}      /* AND: render or skip */
      {messages.length > 0 ? (
        <MessageList items={messages} />
      ) : (
        <EmptyState />
      )}                                                  /* ternary: either/or */
    </div>
  );
}
```

Three tools, one rule each:

- **early `return`** - for whole-component switches like loading states
- **`condition && <El />`** - render or render nothing
- **`condition ? <A /> : <B />`** - render one of two

One caution with `&&`: a count like `items.length && <List />` renders
the number `0` when the list is empty - make the left side a real
boolean (`items.length > 0 && ...`).

```mermaid
graph TD
    D["Data array"] --> M["map with key per item"]
    M --> L["List items"]
    D --> C["Condition checks"]
    C --> Y["Render branch A"]
    C --> N["Render branch B or nothing"]
```

Lists are maps, conditions are expressions, and keys are identities -
that is all of dynamic rendering.

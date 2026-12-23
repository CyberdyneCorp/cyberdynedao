# Components and props

A **component** is a JavaScript function whose name starts with a capital
letter and that returns JSX. That is the entire definition. You build an
app by composing components the way you compose HTML tags.

**Props** are the component's inputs: a single object passed as the
function's first argument. The parent decides the values; the child just
reads them.

```jsx
function Badge({ label, color }) {
  return <span style={{ background: color }}>{label}</span>;
}

function App() {
  return (
    <header>
      <Badge label="New" color="green" />
      <Badge label="Sale" color="red" />
    </header>
  );
}
```

The rules that keep components predictable:

- **Props are read-only.** A component never modifies its own props - if
  it needs data that changes, that is state (next lesson).
- **Data flows down.** Parents pass props to children; there is no way
  for a child to reach up and edit the parent. This one-way flow is what
  makes React apps debuggable.
- **`children` is a prop too.** Whatever you nest between a component's
  tags arrives as `props.children`:

```jsx
function Card({ title, children }) {
  return (
    <section className="card">
      <h3>{title}</h3>
      {children}
    </section>
  );
}

// usage: the paragraph becomes Card's children prop
<Card title="About">
  <p>React was released in 2013.</p>
</Card>
```

```mermaid
graph TD
    A["App"] --> H["Header"]
    A --> M["Main"]
    H --> B1["Badge label New"]
    H --> B2["Badge label Sale"]
    M --> C["Card title About"]
    C --> P["Paragraph children"]
```

Think of a component as a function of its props: same props in, same
markup out.

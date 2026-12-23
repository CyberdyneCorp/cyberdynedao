# JSX — markup inside JavaScript

JSX is the syntax that lets you write HTML-like markup inside JavaScript.
It is not a template language: **it compiles to plain JavaScript function
calls**, so everything JavaScript can do is available inside it.

```jsx
const name = "Ada";
const element = <h1 className="title">Hello, {name}!</h1>;
```

The rules that differ from HTML - these cause 90% of beginner errors:

- **`{expression}` embeds JavaScript.** Anything inside braces is
  evaluated: `{user.name}`, `{2 + 2}`, `{items.length > 0 ? "yes" : "no"}`.
  Statements (`if`, `for`) do not go inside braces - use expressions.
- **`className`, not `class`** - and `htmlFor`, not `for` - because JSX
  attributes are JavaScript property names.
- **Every tag closes.** `<img />`, `<br />`, `<input />` - self-closing
  is mandatory.
- **One root element per return.** Wrap siblings in a fragment
  `<>...</>` when you do not want an extra `<div>`.
- **Attributes take expressions too**: `<img src={user.avatarUrl} />`,
  `<button disabled={isSaving}>`.

A realistic example - a profile card written only with JSX rules:

```jsx
function ProfileCard() {
  const user = { name: "Grace Hopper", role: "Rear Admiral", online: true };
  return (
    <>
      <h2 className="card-title">{user.name}</h2>
      <p>{user.role}</p>
      <span>{user.online ? "online" : "offline"}</span>
    </>
  );
}
```

How the pieces relate:

```mermaid
graph TD
    J["JSX source"] --> C["Compiler build step"]
    C --> F["JavaScript function calls"]
    F --> V["React element tree"]
    V --> D["Real DOM updates"]
```

Remember: JSX is JavaScript wearing HTML clothes - braces switch you
back to code, and the compiler turns the whole thing into function calls.

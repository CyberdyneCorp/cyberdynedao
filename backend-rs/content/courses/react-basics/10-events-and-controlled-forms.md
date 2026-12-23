# Events and controlled forms

React events look like DOM events in camelCase: `onClick`, `onChange`,
`onSubmit`. You pass a **function**, not a string, and React hands it an
event object:

```jsx
function SearchButton() {
  function handleClick(event) {
    console.log("clicked", event.target);
  }
  return <button onClick={handleClick}>Search</button>;
}
```

Two classics to avoid:

- `onClick={handleClick}` passes the function. `onClick={handleClick()}`
  **calls it immediately** during render - a bug every beginner hits once.
- To pass arguments, wrap in an arrow: `onClick={() => remove(item.id)}`.

**Controlled inputs** are the React way to do forms: the input's value
lives in state, and every keystroke updates that state. The input shows
state; typing changes state - one source of truth.

```jsx
import { useState } from "react";

function SignupForm() {
  const [email, setEmail] = useState("");

  function handleSubmit(event) {
    event.preventDefault(); // stop the browser's page reload
    console.log("subscribing", email);
    setEmail("");
  }

  return (
    <form onSubmit={handleSubmit}>
      <input
        type="email"
        value={email}
        onChange={(e) => setEmail(e.target.value)}
        placeholder="you@example.com"
      />
      <button disabled={email === ""}>Subscribe</button>
    </form>
  );
}
```

Notice what one source of truth buys you for free: the button disables
itself while the field is empty, and clearing the form is one setter call.

```mermaid
graph LR
    T["User types"] --> OC["onChange fires"]
    OC --> SS["setEmail updates state"]
    SS --> RE["Re-render"]
    RE --> IV["Input shows state value"]
    IV --> T
```

Remember: in a controlled form, the state is the form - the DOM just
displays it.

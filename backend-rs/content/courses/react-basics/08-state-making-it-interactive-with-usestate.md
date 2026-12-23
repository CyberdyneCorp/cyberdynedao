# State — making it interactive with useState

Props come from outside; **state is data a component owns**. When state
changes, React re-renders the component so the screen always matches the
data. The `useState` hook gives a component one piece of state:

```jsx
import { useState } from "react";

function Counter() {
  const [count, setCount] = useState(0); // 0 is the initial value
  return (
    <button onClick={() => setCount(count + 1)}>
      Clicked {count} times
    </button>
  );
}
```

`useState` returns a pair: the **current value** and a **setter**. The
rules:

- **Never assign to state directly.** `count = 5` changes a local
  variable and React never knows. Only the setter (`setCount(5)`)
  triggers a re-render.
- **State updates are replacements, not edits.** For objects and arrays,
  create a new one instead of mutating:

```jsx
const [todos, setTodos] = useState([]);

// right: a new array
setTodos([...todos, { id: 3, text: "Learn state" }]);

// wrong: React cannot see this mutation
todos.push({ id: 3, text: "Learn state" });
```

- **Updates based on the previous value use the function form**, which is
  safe even when several updates happen together:
  `setCount(prev => prev + 1)`.
- **Each component instance has its own state.** Render three `Counter`
  components and you get three independent counts.
- **Hooks are called at the top level** of the component - never inside
  an `if` or a loop - so React can match them between renders.

```mermaid
graph LR
    I["Initial value"] --> V["count value"]
    V --> R["Rendered UI"]
    R --> K["Click event"]
    K --> SET["setCount called"]
    SET --> RR["React re-renders"]
    RR --> V
```

The whole trick of React is here: call the setter, get a fresh render,
and the UI is never out of sync with the data.

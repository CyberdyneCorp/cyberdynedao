# useEffect and fetching data

Rendering must be pure: same props and state in, same JSX out. But real
apps also need **side effects** - fetching data, setting timers, talking
to the browser outside the component. `useEffect` is the escape hatch:
it runs your function **after** the render is on screen.

```jsx
import { useEffect, useState } from "react";

function UserProfile({ userId }) {
  const [user, setUser] = useState(null);

  useEffect(() => {
    let cancelled = false;
    fetch(`/api/users/${userId}`)
      .then((res) => res.json())
      .then((data) => {
        if (!cancelled) setUser(data);
      });
    return () => {
      cancelled = true; // cleanup: ignore late responses
    };
  }, [userId]); // re-run only when userId changes

  if (!user) return <p>Loading...</p>;
  return <h2>{user.name}</h2>;
}
```

The second argument - the **dependency array** - decides when the effect
runs:

- `[]` - once, after the first render (mount)
- `[userId]` - after the first render and again whenever `userId` changes
- omitted - after **every** render (almost never what you want)

The **cleanup function** you return runs before the effect re-runs and
when the component unmounts - the place to cancel requests, clear
intervals, and unsubscribe. The `cancelled` flag above prevents a slow
old response from overwriting a newer one.

Common beginner traps:

- Setting state unconditionally inside an effect with no dependency
  array - render, effect, setState, render, effect... an **infinite
  loop**.
- Lying about dependencies. If the effect uses a value, list it.
- Reaching for `useEffect` for derived data. `const total = items.length`
  needs no effect - compute it during render.

```mermaid
graph TD
    R["Render commits to screen"] --> E["Effect runs"]
    E --> F["fetch or subscribe"]
    F --> S["setState with result"]
    S --> R2["Re-render with data"]
    DEP["Dependency change"] --> CL["Cleanup runs"]
    CL --> E
```

Think of useEffect as: after showing this on screen, synchronize me with
the outside world - and here is how to undo it.

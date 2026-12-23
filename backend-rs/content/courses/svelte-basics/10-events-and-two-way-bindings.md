# Events and two-way bindings

**Events** are plain DOM attributes with a function value: `onclick`,
`oninput`, `onsubmit`. Lowercase, like HTML - not camelCase:

```svelte
<script>
  let count = $state(0);
  function handleClick() {
    count++;
  }
</script>

<button onclick={handleClick}>Clicked {count} times</button>
<button onclick={() => (count = 0)}>Reset</button>
```

The same classic mistake applies as in every framework:
`onclick={handleClick}` passes the function; `onclick={handleClick()}`
calls it during render. Wrap in an arrow to pass arguments.

**Bindings** are Svelte's shortcut for forms. Where React requires the
value/onChange pair, Svelte gives you **`bind:value`** - two-way binding
between an input and state:

```svelte
<script>
  let email = $state("");

  function handleSubmit(event) {
    event.preventDefault(); // stop the browser's page reload
    console.log("subscribing", email);
    email = "";
  }
</script>

<form onsubmit={handleSubmit}>
  <input type="email" bind:value={email} placeholder="you@example.com" />
  <button disabled={email === ""}>Subscribe</button>
</form>
```

Typing updates `email`; assigning to `email` updates the field. One
source of truth, zero plumbing - the disabled button and the one-line
reset come for free.

Other useful bindings: `bind:checked` (checkboxes), `bind:group` (radio
sets), `bind:this` (a reference to the DOM element).

```mermaid
graph LR
    T["User types"] --> B["bind value"]
    B --> S["email state"]
    S --> V["Input displays state"]
    S --> D["Button disabled logic"]
    SET["Assignment email equals empty"] --> S
```

Events react to the user; bindings keep state and inputs in lockstep -
both with plain HTML-looking syntax.

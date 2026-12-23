# $effect and loading data

Rendering is pure; talking to the outside world is not. **`$effect`**
runs a function after the component is on screen and re-runs it when any
state it **reads** changes - dependencies are tracked automatically, no
dependency array to maintain:

```svelte
<script>
  let { userId } = $props();
  let user = $state(null);

  $effect(() => {
    let cancelled = false;
    fetch(`/api/users/${userId}`)
      .then((res) => res.json())
      .then((data) => {
        if (!cancelled) user = data;
      });
    return () => {
      cancelled = true; // cleanup: ignore late responses
    };
  });
</script>

{#if user}
  <h2>{user.name}</h2>
{:else}
  <p>Loading...</p>
{/if}
```

Because the effect reads `userId`, it re-runs when `userId` changes -
automatically. The **returned function is the cleanup**: it runs before
each re-run and when the component is destroyed, the place to cancel
requests, clear intervals and unsubscribe.

For simple page-load fetches there is an even more direct tool - the
**`{#await}` block** renders a promise's three states inline:

```svelte
<script>
  let postsPromise = fetch("/api/posts").then((r) => r.json());
</script>

{#await postsPromise}
  <p>Loading posts...</p>
{:then posts}
  <ul>
    {#each posts as post (post.id)}
      <li>{post.title}</li>
    {/each}
  </ul>
{:catch error}
  <p>Failed: {error.message}</p>
{/await}
```

When to use which: `{#await}` for fire-once page data; `$effect` when
the work depends on changing state or needs cleanup.

One warning, same as every framework: **do not use `$effect` for derived
values**. `let total = $derived(items.length)` - not an effect that
assigns state, which invites loops and sync bugs.

```mermaid
graph TD
    R["Component on screen"] --> E["effect runs"]
    E --> F["fetch or subscribe"]
    F --> S["state assignment"]
    S --> UI["Markup updates"]
    DEP["Read state changes"] --> CL["Cleanup runs"]
    CL --> E
```

Effects synchronize you with the outside world; awaits render a promise;
derived values need neither.

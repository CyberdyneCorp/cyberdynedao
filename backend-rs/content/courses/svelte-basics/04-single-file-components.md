# Single-file components

A Svelte component is a `.svelte` file with up to three sections -
**logic, markup and style** - and the file name (capitalized) is the
component's name:

```svelte
<!-- ProfileCard.svelte -->
<script>
  const user = { name: "Grace Hopper", role: "Rear Admiral", online: true };
</script>

<h2 class="card-title">{user.name}</h2>
<p>{user.role}</p>
<span>{user.online ? "online" : "offline"}</span>

<style>
  .card-title {
    color: navy;
  }
</style>
```

The rules that make this pleasant:

- **Markup is HTML.** Unlike JSX there is no `className`, no mandatory
  single root, no self-closing requirements beyond HTML's own. `{...}`
  embeds any JavaScript expression, exactly like you would hope.
- **Styles are scoped by default.** That `.card-title` rule applies only
  to this component - the compiler adds a unique class under the hood,
  so components never leak CSS into each other.
- **The script runs once per component instance**, setting up its state
  and functions.

Using a component is an import plus a tag:

```svelte
<!-- App.svelte -->
<script>
  import ProfileCard from "./ProfileCard.svelte";
</script>

<main>
  <ProfileCard />
  <ProfileCard />
</main>
```

```mermaid
graph TD
    F["ProfileCard.svelte"] --> SC["script - logic"]
    F --> MK["markup - HTML plus braces"]
    F --> ST["style - scoped CSS"]
    APP["App.svelte"] --> I["import ProfileCard"]
    I --> U["Use as a tag"]
```

One file, three concerns, zero configuration - that is the component
model.

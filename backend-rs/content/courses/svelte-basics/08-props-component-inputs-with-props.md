# Props — component inputs with $props

Props are the data a component receives from its parent. In modern
Svelte you declare them by destructuring **`$props()`**, with plain
JavaScript defaults:

```svelte
<!-- Badge.svelte -->
<script>
  let { label, color = "gray" } = $props();
</script>

<span style="background: {color}">{label}</span>
```

```svelte
<!-- App.svelte -->
<script>
  import Badge from "./Badge.svelte";
</script>

<header>
  <Badge label="New" color="green" />
  <Badge label="Sale" color="red" />
  <Badge label="Draft" />   <!-- uses the gray default -->
</header>
```

The rules mirror every component system:

- **Data flows down.** The parent chooses the values; the child reads
  them. A child does not reassign its own props.
- **Defaults are destructuring defaults** - `color = "gray"` applies
  when the parent omits the prop.
- **`children` is a snippet prop.** Content nested between a component's
  tags arrives as `children`, rendered with `{@render}`:

```svelte
<!-- Card.svelte -->
<script>
  let { title, children } = $props();
</script>

<section class="card">
  <h3>{title}</h3>
  {@render children()}
</section>
```

```svelte
<Card title="About">
  <p>Svelte was released in 2016.</p>
</Card>
```

```mermaid
graph TD
    A["App"] --> B1["Badge label New"]
    A --> B2["Badge label Sale"]
    A --> C["Card title About"]
    C --> CH["children snippet rendered"]
```

Same one-way rule as everywhere: values go down as props; changes go up
as events - which is the next lesson.

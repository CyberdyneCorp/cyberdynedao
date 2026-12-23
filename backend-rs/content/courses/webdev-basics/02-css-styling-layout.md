# CSS: styling & layout

**CSS** (Cascading Style Sheets) controls **presentation**. You write **rules**: a
**selector** picks elements, and **declarations** set properties.

```css
/* selector { property: value; } */
h1 { color: #2563eb; font-size: 2rem; }
.card { padding: 16px; border-radius: 8px; }
#hero { background: black; }
nav a:hover { text-decoration: underline; }
```

Selectors target by **tag** (`h1`), **class** (`.card`, reusable), **id**
(`#hero`, unique), and combinations/states (`:hover`). When rules conflict, the
**cascade** decides by **specificity** (id > class > tag) and source order.

**The box model** — every element is a box of four layers, and understanding it
ends 90% of layout confusion:

```
+--------- margin ---------+
|  +------ border ------+  |
|  |  +-- padding --+   |  |
|  |  |  content    |   |  |
|  |  +-------------+   |  |
|  +-------------------+  |
+-------------------------+
```

`content` → `padding` (inside the border) → `border` → `margin` (space outside).

**Modern layout** uses two systems instead of old hacks:

- **Flexbox** — one-dimensional (a row or column). Great for toolbars, nav, and
  distributing space: `display: flex; justify-content: space-between;`.
- **Grid** — two-dimensional (rows *and* columns). Great for page layouts:
  `display: grid; grid-template-columns: 1fr 3fr;`.

**Responsive design** adapts to screen size with **media queries** and relative
units (`rem`, `%`, `vw`) instead of fixed pixels:

```css
@media (max-width: 600px) { .sidebar { display: none; } }
```

The mental model: **HTML is the skeleton, CSS is the skin and pose.** Keep style
*out* of HTML (no inline `style=` everywhere) so a design change is one CSS edit,
not a hundred. Flexbox + Grid + media queries cover almost everything you'll
build.

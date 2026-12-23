# Architectures: SSR, SPA & beyond

How a web app splits work between server and browser is its **rendering
architecture**, and it shapes performance, SEO, and complexity.

- **Multi-page app (MPA) / classic SSR** — the **server renders full HTML** for
  each page; every navigation is a fresh request. Simple, great SEO and fast
  first paint, but whole-page reloads feel less fluid. (PHP, Rails, Django,
  classic.)
- **Single-page app (SPA)** — the server sends a near-empty HTML shell plus a
  **JavaScript bundle**; the browser renders everything and fetches **data** (JSON)
  via APIs, swapping views **without full reloads**. Fluid and app-like, but a
  heavier initial download, and SEO/first-paint need care. (React/Vue/Svelte
  SPAs.)
- **Modern SSR + hydration** — render HTML on the server **and** ship JS that
  "**hydrates**" it into an interactive SPA. Best of both: fast first paint + SEO +
  rich interactivity. (Next.js, SvelteKit, Nuxt.)
- **SSG / ISR** — pre-render pages at **build time** (static site generation) and
  optionally revalidate (incremental static regeneration). Fastest and cheapest
  for content that changes rarely.

The trade-off axis is **where rendering happens** (server vs client) and **when**
(build, request, or runtime):

```
SSR/SSG: fast first paint, SEO-friendly, server cost
SPA:     fluid interaction, simple hosting, slower first paint, SEO effort
```

A crucial consequence of any architecture where the browser holds logic: **the
client is untrusted.** Whatever the frontend does — validation, hiding admin
buttons — can be bypassed, so **security and validation must live on the server**.
The frontend is for *experience*; the backend is for *truth*. Most teams now reach
for a **meta-framework** (Next/SvelteKit) that lets you choose SSR/SSG/SPA
**per route**, which is the pragmatic default.

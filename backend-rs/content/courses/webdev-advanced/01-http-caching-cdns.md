# HTTP caching & CDNs

The fastest request is one you never make. **Caching** stores responses so they
can be reused, and the web has a rich, layered caching model built into HTTP.

**Browser caching via headers** — the server tells the browser how long a response
is fresh and how to revalidate:

- **`Cache-Control`** — the main control: `max-age=3600` (fresh for an hour),
  `no-store` (never cache — for sensitive/dynamic data), `private` vs `public`,
  `immutable`.
- **Validators** — when a cached copy *might* be stale, the browser revalidates
  cheaply with **`ETag`** (a content fingerprint) or **`Last-Modified`**; the
  server replies **304 Not Modified** (no body) if nothing changed.

**Cache-busting for static assets** — the standard trick: give built files
**content-hashed names** (`app.9f3a2.js`) and serve them with a long
`max-age=immutable`. New deploy → new hash → new URL, so caches never serve stale
code, yet unchanged files stay cached forever.

**CDNs (Content Delivery Networks)** push your content to **edge servers** in
hundreds of cities, so users fetch from a nearby node (Networking/System Design
tracks). They slash latency, offload your origin, absorb traffic spikes, and help
defend against DDoS — increasingly they cache not just images/JS/CSS but whole
pages and even API responses at the edge.

**Where caching lives** (layered, each catching what it can):

```
Browser cache → CDN/edge → reverse proxy → application cache (Redis) → DB cache
```

The subtle, eternal hazard is **invalidation** — making sure nobody serves stale
data after an update (System Design's "two hard things"). Strategies: short TTLs,
**purging** the CDN on deploy, content-hashed URLs for immutable assets, and
`no-store` for anything user-specific or sensitive. Get caching right and you cut
latency and cost dramatically; get invalidation wrong and users see yesterday's
data — so cache **static, public, slow-changing** things hardest, and be careful
with the rest.

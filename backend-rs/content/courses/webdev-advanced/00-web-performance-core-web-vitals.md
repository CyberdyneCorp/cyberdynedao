# Web performance & Core Web Vitals

Performance is a feature: faster sites convert better, rank higher, and cost less.
The browser turns your files into pixels via the **critical rendering path** —
parse HTML → build DOM, parse CSS → build CSSOM, run JS, combine into the render
tree, **layout**, **paint**. Anything that blocks this delays what the user sees.

Google's **Core Web Vitals** are the metrics that matter (and affect SEO):

- **LCP (Largest Contentful Paint)** — when the main content appears. Target
  **< 2.5 s**. Hurt by slow servers, render-blocking resources, big images.
- **INP (Interaction to Next Paint)** — responsiveness to input. Target
  **< 200 ms**. Hurt by heavy JavaScript blocking the main thread.
- **CLS (Cumulative Layout Shift)** — visual stability (things jumping around).
  Target **< 0.1**. Fixed by reserving space for images/ads.

The biggest levers, roughly in order of impact:

- **Ship less JavaScript.** JS is the most expensive resource (download + parse +
  execute on the main thread). **Code-split** and **lazy-load** so each route
  loads only what it needs; **tree-shake** dead code.
- **Optimise images** — modern formats (WebP/AVIF), correct sizes, `loading="lazy"`.
  Images are usually the heaviest bytes.
- **Minify & compress** (gzip/Brotli) all text assets; **bundle** to cut requests
  (less critical with HTTP/2 multiplexing).
- **Load critical things first, defer the rest** — `async`/`defer` scripts, inline
  critical CSS, preload key assets.
- **Cache** aggressively (next lesson) and serve from a **CDN** near the user.

Page weight has a roughly linear cost in load time on slower connections, so every
kilobyte you cut helps the users who need it most:

```plot
{"title": "Load time grows with JS bundle size (≈3G, ~1.5 MB/s effective)", "xLabel": "JS bundle size (MB)", "yLabel": "approx load+parse (s)", "xRange": [0, 5], "yRange": [0, 8], "functions": [{"expr": "x * 1.5", "label": "≈ size × (download + parse)", "color": "#dc2626"}]}
```

The mindset: **measure, then fix the biggest thing.** Use Lighthouse/WebPageTest,
watch the Vitals on real users (RUM), and remember the cheapest byte is the one
you never send.

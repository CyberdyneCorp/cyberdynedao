
# Interactive & AI-assisted visualisation

Static figures are giving way to **interactive** ones for large or
high-dimensional data. The toolkit — Plotly, Bokeh, D3, Vega-Lite, and
notebook widgets — supports Shneiderman's mantra: *"overview first, zoom and
filter, then details on demand."* For genomics and single-cell atlases, tile
servers (Deck.gl, cellxgene) stream millions of points so users can pan, brush
and link selections across coordinated views.

```mermaid
flowchart LR
  A[Overview] --> B[Zoom + filter]
  B --> C[Brush / linked views]
  C --> D[Details on demand]
  D --> A
```

**AI now enters the pipeline** at three points. (1) *Generation* —
natural-language-to-chart systems and LLM copilots in notebooks translate a
prompt into Vega-Lite or ggplot code. (2) *Layout and embedding* — the
neural-network-based UMAP and parametric, GPU-accelerated t-SNE scale embeddings
to tens of millions of cells. (3) *Captioning and accessibility* — vision models
draft alt-text and summarise trends for screen readers.

```plot
{"title": "Embedding runtime scaling vs dataset size", "xLabel": "Cells (relative)", "yLabel": "Relative runtime", "xRange": [0, 10], "yRange": [0, 25], "grid": true, "functions": [{"expr": "x^1.2", "label": "Modern GPU embedding", "color": "#16a34a"}]}
```

The cautions sharpen rather than vanish. Interactivity must not hide the
default view's honesty; AI-generated charts inherit the model's blind spots and
**must be checked** for misleading axes, wrong scale types and fabricated trends;
and accessibility — colour-blind-safe palettes, alt-text, direct labels — is a
requirement, not a finishing touch.

**Next:** test your mastery.

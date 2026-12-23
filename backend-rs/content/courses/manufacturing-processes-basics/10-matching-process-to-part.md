
# Matching process to part

No process is best for everything. Selection balances **geometry** (size,
complexity, wall thickness), **material**, **tolerance and finish**, **production
volume**, and **cost**. The dominant lever is usually volume, because tooling
cost is amortized over the batch.

A simple cost model splits **fixed tooling cost** $C_t$ over a quantity $Q$ plus a
**variable per-part cost** $c_v$:

$$C_{\text{unit}} = c_v + \frac{C_t}{Q}$$

Die casting and stamping have large $C_t$ but tiny $c_v$, so unit cost falls fast
with volume; machining and additive have near-zero $C_t$ but high $c_v$, so they
win only at low volume. The crossover sets the **break-even quantity**.

```plot
{"title": "Unit cost vs volume: low-tooling vs high-tooling process", "xLabel": "quantity Q", "yLabel": "unit cost (currency)", "xRange": [1, 1000], "yRange": [0, 120], "grid": true, "functions": [{"expr": "80 + 200/x", "label": "machining (high c_v, low C_t)", "color": "#dc2626"}, {"expr": "10 + 20000/x", "label": "die casting (low c_v, high C_t)", "color": "#2563eb"}]}
```

Rules of thumb: high volume + complex shape -> casting or molding; sheet parts
in volume -> stamping; tight tolerance features -> finish-machine; one-offs or
internal channels -> additive. Real selection iterates these against tolerance
and material limits.

**Next:** test what you've learned.

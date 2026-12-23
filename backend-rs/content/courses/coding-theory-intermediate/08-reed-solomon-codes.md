# Reed–Solomon codes

**Reed–Solomon (RS)** codes work on **symbols** (groups of bits, typically bytes)
rather than single bits, using arithmetic over a **Galois field** $\mathrm{GF}(2^m)$.
An $\mathrm{RS}(n,k)$ code adds $n-k$ parity symbols and can **correct up to
$t = \frac{n-k}{2}$ symbol errors** anywhere in the block.

The key idea: treat the $k$ data symbols as a polynomial and evaluate it at $n$
points (or, equivalently, oversample). Because $n - k$ extra evaluations are
redundant, any $k$ correct symbols are enough to recover the polynomial — RS is a
**maximum-distance-separable (MDS)** code, the best possible $d_{\min} = n - k + 1$.

Crucially, a *burst* of bit errors usually corrupts only a **few symbols**, so
RS shrugs off bursts that would defeat a bit-level code. RS(255, 223) — 32 parity
bytes correcting 16 byte-errors — protected the Voyager deep-space link; RS codes
also armour CDs, DVDs, QR codes and (historically) hard drives.

```mermaid
flowchart LR
  DATA["k data symbols"] --> RSENC["RS encoder<br/>(+ n−k parity symbols)"]
  RSENC --> BLK["n-symbol block"]
  BLK --> CH["channel<br/>(bursts → few bad symbols)"]
  CH --> RSDEC["RS decoder<br/>locate + correct ≤ t symbols"]
  RSDEC --> OUT["recovered data"]
```

As the number of corrupted symbols approaches the limit $t$, decoding still
succeeds; beyond it, the decoder either fails loudly or (rarely) miscorrects:

```plot
{"title": "RS block-failure vs symbol-error rate (qualitative)", "xLabel": "symbol error rate", "yLabel": "block failure probability", "xRange": [0, 0.2], "yRange": [0, 1.05], "functions": [{"expr": "1/(1 + exp(-90*(x - 0.063)))", "label": "RS(255,223), t = 16", "color": "#2563eb"}], "points": [{"x": 0.063, "y": 0.5, "label": "≈ t/n threshold", "color": "#dc2626", "size": 6}]}
```

**Next:** spreading errors out so codes can cope — interleaving.

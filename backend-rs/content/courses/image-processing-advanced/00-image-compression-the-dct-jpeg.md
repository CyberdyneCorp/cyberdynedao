# Image compression & the DCT (JPEG)

Compression exploits **redundancy**: neighbouring pixels are correlated, and the eye
tolerates losing high-frequency detail. **JPEG** is the canonical lossy pipeline.

```mermaid
flowchart LR
  RGB["RGB image"] --> YCC["Colour transform RGB to YCbCr + chroma subsample"]
  YCC --> BLK["Split into 8x8 blocks"]
  BLK --> DCT["2-D DCT per block"]
  DCT --> Q["Quantise (quality-controlled table)"]
  Q --> ZZ["Zig-zag scan"]
  ZZ --> ENT["Run-length + Huffman entropy coding"]
  ENT --> JPG["JPEG bitstream"]
```

The heart is the **Discrete Cosine Transform**. Each 8×8 block is rewritten as a sum
of cosine **basis patterns** of increasing frequency; natural images concentrate
energy in the low-frequency basis functions (top-left), leaving most high-frequency
coefficients near zero. **Quantisation** then divides by a table — coarser for
high frequencies (the eye won't miss them) — zeroing most of them. That is where the
loss, and the compression, happens.

Here are the first few 1-D DCT basis cosines $\cos\!\big(\tfrac{\pi(2x+1)u}{16}\big)$;
higher $u$ = finer ripples, the ones quantisation discards first:

```plot
{"title": "1-D DCT basis functions (low u kept, high u quantised away)", "xLabel": "pixel position x in block", "yLabel": "amplitude", "xRange": [0, 7], "yRange": [-1.2, 1.2], "functions": [{"expr": "cos(pi*(2*x+1)*1/16)", "label": "u = 1", "color": "#2563eb"}, {"expr": "cos(pi*(2*x+1)*2/16)", "label": "u = 2", "color": "#16a34a"}, {"expr": "cos(pi*(2*x+1)*4/16)", "label": "u = 4", "color": "#dc2626"}]}
```

The **quality** knob just scales the quantisation table — lower quality = bigger
divisors = more zeros = smaller file but visible **blocking** at the 8×8 edges.

**Next:** a different basis — wavelets and JPEG2000.

# Coding & compression

To store or send symbols we assign each a binary **codeword**. We want short
codes for frequent symbols (like Morse: E is one dot, Z is long). **Shannon's
source coding theorem** says the average code length can get arbitrarily close to
the **entropy** $H$ — but never below it.

$$H(X) \le \bar{L} < H(X) + 1.$$

So entropy is the hard limit of lossless compression. The gap between a naive
fixed-length code and $H$ is **redundancy** — exactly what ZIP, PNG and Huffman
coding squeeze out:

```plot
{"title": "Compression limit: you can't beat entropy", "xLabel": "p", "yLabel": "bits per symbol", "xRange": [0, 1], "yRange": [0, 1.25], "functions": [{"expr": "-(x*log2(x) + (1-x)*log2(1-x))", "label": "entropy H(p) — best possible", "color": "#2563eb"}, {"expr": "1", "label": "naive 1-bit code", "color": "#94a3b8"}]}
```

The shaded gap (between the grey line and the blue curve) is the compressible
redundancy — largest when the source is predictable.

## Prefix codes & Huffman

A **prefix code** (no codeword is a prefix of another) is instantly decodable.
**Huffman coding** builds the optimal one by repeatedly merging the two least
likely symbols — used in JPEG, MP3, DEFLATE (ZIP/gzip) and HTTP/2 header
compression. **Arithmetic / range coding** gets even closer to $H$ for skewed
sources.

**Next:** comparing two distributions — cross-entropy & KL.

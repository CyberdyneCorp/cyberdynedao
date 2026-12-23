# Source coding

**Source coding** (compression) removes redundancy so you spend channel
resources only on real information. The target is the source entropy $H$.

## Variable-length codes and the prefix property

Frequent symbols deserve short codewords. To decode a stream with no separators,
codewords must satisfy the **prefix property**: no codeword is a prefix of
another. Then decoding is unambiguous.

## Huffman coding

**Huffman's** algorithm builds the optimal prefix code by repeatedly merging the
two least-likely symbols into a binary tree:

```mermaid
flowchart TB
  ROOT(("root"))
  ROOT -->|0| A["A (p=0.5) -> 0"]
  ROOT -->|1| N1(("."))
  N1 -->|0| B["B (p=0.25) -> 10"]
  N1 -->|1| N2(("."))
  N2 -->|0| C["C (p=0.125) -> 110"]
  N2 -->|1| D["D (p=0.125) -> 111"]
```

For that source the average length is $0.5(1)+0.25(2)+0.125(3)+0.125(3) = 1.75$
bits/symbol -- exactly the entropy here, so it is optimal.

The closer a symbol's probability is to a power of $1/2$, the closer its ideal
length $-\log_2 p$ is to an integer -- and the tighter Huffman packs:

```plot
{"title": "Ideal codeword length = -log2(p)", "xLabel": "symbol probability p", "yLabel": "ideal length (bits)", "xRange": [0.01, 1], "yRange": [0, 7], "grid": true, "functions": [{"expr": "-log2(x)", "label": "-log2(p)"}]}
```

## The compression toolbox

| Method | Idea | Used in |
|--------|------|---------|
| **Huffman** | optimal symbol-by-symbol prefix code | JPEG, MP3, DEFLATE |
| **Arithmetic / range** | code a whole message as one fraction | H.264/265, JPEG2000 |
| **LZ77 / LZ78** | replace repeats with back-references | gzip, PNG, ZIP |
| **Run-length** | count runs of repeats | fax, simple images |

These are **lossless**. Media codecs (JPEG, MP3, H.265) first throw away
perceptually irrelevant detail (**lossy**), then entropy-code the rest.

```matlab
p = [0.5 0.25 0.125 0.125];
H = -sum(p .* log2(p));       % 1.75 bits/symbol
```

```python
import numpy as np
p = np.array([0.5, 0.25, 0.125, 0.125])
H = -np.sum(p*np.log2(p))     # 1.75 bits/symbol
```

> **Practical insight:** compress *before* you encrypt or channel-code.
> Compressed data looks random, so adding error-correction redundancy afterward
> is what protects it on the wire.

**Next:** the messy realities the AWGN model ignores -- channel impairments.

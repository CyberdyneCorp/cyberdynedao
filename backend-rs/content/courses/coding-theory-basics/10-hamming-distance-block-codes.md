# Hamming distance & block codes

The **Hamming distance** between two binary words is the number of positions where
they differ — e.g. $d(\texttt{10110}, \texttt{10011}) = 2$. A code is a chosen set
of valid codewords scattered in this space; noise nudges a codeword to a nearby
word, and the decoder snaps it back to the **closest** valid codeword.

The power of a code is its **minimum distance** $d_{\min}$, the smallest distance
between any two codewords. From it everything follows:

- **Detect** up to $d_{\min} - 1$ errors.
- **Correct** up to $\left\lfloor \frac{d_{\min} - 1}{2} \right\rfloor$ errors.

So a code with $d_{\min} = 3$ corrects **1** error (and detects 2). The simplest
example is the **3× repetition code**: send each bit three times and take a
majority vote. It has $d_{\min} = 3$, so it corrects one flip — at a brutal rate of
$R = 1/3$. Its error probability after voting drops sharply as the channel improves:

```plot
{"title": "Repetition-3 majority vote: error vs raw bit error p", "xLabel": "raw bit error p", "yLabel": "post-decode error", "xRange": [0, 0.5], "yRange": [0, 0.5], "functions": [{"expr": "3*x^2 - 2*x^3", "label": "P(error) = 3p² − 2p³", "color": "#dc2626"}, {"expr": "x", "label": "uncoded (= p)", "color": "#94a3b8"}], "points": [{"x": 0.1, "y": 0.028, "label": "p = 0.1 → ≈ 0.028", "color": "#16a34a", "size": 6}]}
```

Below $p = 0.5$ the coded curve sits under the uncoded line — coding helps. The
art is achieving large $d_{\min}$ at a **good rate**, which is exactly what linear
block codes deliver next.

**Next:** test what you've learned.

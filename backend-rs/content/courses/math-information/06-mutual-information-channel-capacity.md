# Mutual information & channel capacity

**Mutual information** $I(X;Y) = H(X) - H(X\mid Y)$ is how much observing $Y$
reduces your uncertainty about $X$ — the information one variable carries about
another. It underlies feature selection, registration, and decoding.

## Sending bits through noise

A channel corrupts symbols. The simplest is the **binary symmetric channel**: each
bit flips with probability $p$.

```mermaid
flowchart LR
  X["message bit X"] --> C["noisy channel (flips with prob p)"]
  C --> Y["received bit Y"]
```

Its **capacity** — the maximum reliable bits per use — is

$$C = 1 - H(p).$$

A clean channel ($p=0$) carries 1 bit; pure noise ($p=0.5$) carries **nothing**;
oddly, $p=1$ is perfect again (just invert every bit):

```plot
{"title": "Binary symmetric channel: capacity C = 1 − H(p)", "xLabel": "bit-flip probability p", "yLabel": "capacity (bits/use)", "xRange": [0, 1], "yRange": [0, 1.1], "functions": [{"expr": "1 + (x*log2(x) + (1-x)*log2(1-x))", "label": "C = 1 − H(p)", "color": "#2563eb"}], "points": [{"x": 0.5, "y": 0, "label": "p = 0.5: useless channel", "color": "#dc2626", "size": 7}]}
```

Shannon's **noisy-channel coding theorem** says that *below* capacity you can
drive errors arbitrarily low with the right **error-correcting code** — the
foundation of Wi-Fi, 5G, deep-space links, QR codes and storage (RAID, ECC RAM).

**Next:** compute entropy and KL in code.

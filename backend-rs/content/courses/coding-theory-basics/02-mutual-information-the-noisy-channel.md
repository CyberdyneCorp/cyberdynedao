# Mutual information & the noisy channel

Send $X$, receive $Y$ through a noisy channel. How much does $Y$ tell you about
$X$? That is the **mutual information**

$$I(X;Y) = H(X) - H(X\mid Y),$$

the entropy of the input minus what *remains* uncertain after seeing the output.
No noise → $I = H(X)$ (the output pins down the input); pure noise → $I = 0$.

The textbook model is the **binary symmetric channel (BSC)**: each bit is flipped
independently with probability $p$.

```mermaid
flowchart LR
  X0["sent 0"] -->|"1 − p"| Y0["received 0"]
  X0 -->|"p (flip)"| Y1["received 1"]
  X1["sent 1"] -->|"p (flip)"| Y0
  X1 -->|"1 − p"| Y1
```

The noise the channel injects is exactly the binary entropy of the flip
probability, $H(p)$. At $p = 0.5$ the bit is destroyed ($I = 0$); near $p = 0$ or
$p = 1$ almost all information survives:

```plot
{"title": "Information lost to a BSC equals H(p)", "xLabel": "flip probability p", "yLabel": "bits of noise H(p)", "xRange": [0, 1], "yRange": [0, 1.1], "functions": [{"expr": "-(x*log2(x) + (1-x)*log2(1-x))", "label": "noise H(p)", "color": "#dc2626"}], "points": [{"x": 0.5, "y": 1, "label": "channel useless (p = 0.5)", "color": "#94a3b8", "size": 7}]}
```

Mutual information is the raw material of capacity: maximise it over the input and
you get the most a channel can carry.

**Next:** that maximum — channel capacity.

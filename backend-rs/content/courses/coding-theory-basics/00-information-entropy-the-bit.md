# Information, entropy & the bit

Information theory measures **surprise**. A certain event carries no information;
a rare one carries a lot. The information of an outcome with probability $p$ is

$$I = \log_2 \frac1p \quad\text{bits}.$$

Average it over all outcomes and you get the **entropy** $H$ — the average number
of bits needed to describe a source:

$$H(X) = -\sum_i p_i \log_2 p_i.$$

For a single biased bit (probability $p$ of a $1$) this is the **binary entropy
function** $H(p) = -p\log_2 p - (1-p)\log_2(1-p)$. It is $0$ at $p=0$ or $p=1$
(no surprise) and peaks at exactly **1 bit** when $p = 0.5$ (maximum uncertainty):

```plot
{"title": "Binary entropy function H(p)", "xLabel": "p (probability of a 1)", "yLabel": "H(p) in bits", "xRange": [0, 1], "yRange": [0, 1.1], "functions": [{"expr": "-(x*log2(x) + (1-x)*log2(1-x))", "label": "H(p)", "color": "#2563eb"}], "points": [{"x": 0.5, "y": 1, "label": "max = 1 bit at p = 0.5", "color": "#dc2626", "size": 7}]}
```

Entropy is the **floor** on lossless compression and the budget every code must
respect. The whole subject is one tension: pack information tightly (compression)
yet survive noise (error correction).

**Next:** what a noisy channel does to information.

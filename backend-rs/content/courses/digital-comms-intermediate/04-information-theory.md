# Information theory

In 1948 Claude Shannon founded the entire field with one paper. It answers two
questions exactly: how few bits can represent a source (**entropy**), and how
fast can a channel carry them reliably (**capacity**).

## Entropy: the irreducible bits

The **entropy** of a source is the average information per symbol, in bits:

$$H(X) = -\sum_i p_i \log_2 p_i.$$

A fair coin has $H = 1$ bit; a biased coin carries **less** (you can guess it).
Entropy is the floor: no lossless compressor can beat it. For a binary source it
is maximal at $p = 0.5$ and zero at the certain extremes:

```plot
{"title": "Binary entropy: maximal at p = 0.5", "xLabel": "probability p of a 1", "yLabel": "H(p) (bits)", "xRange": [0.001, 0.999], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "-(x*log2(x) + (1-x)*log2(1-x))", "label": "H(p)"}]}
```

## Mutual information

**Mutual information** $I(X;Y)$ measures how many bits the channel output $Y$
tells you about the input $X$ -- the actual information that survives the noise:

$$I(X;Y) = H(X) - H(X\mid Y).$$

Capacity is the mutual information **maximized** over all input distributions.

## The Shannon capacity bound

For an AWGN channel of bandwidth $B$ and signal-to-noise ratio $S/N$, the maximum
error-free rate is the celebrated:

$$C = B\,\log_2\!\left(1 + \frac{S}{N}\right) \;[\text{bits/s}].$$

No code, no modulation, no cleverness can beat $C$. Slide bandwidth and watch the
capacity climb (with $S/N$ fixed); note capacity grows **linearly** with
bandwidth but only **logarithmically** with power:

```plot
{"title": "Shannon capacity vs bandwidth (slide SNR), B in MHz", "xLabel": "bandwidth B (MHz)", "yLabel": "capacity C (Mbit/s)", "xRange": [0, 100], "yRange": [0, 800], "grid": true, "controls": [{"name": "snr", "range": [1, 1000], "value": 100, "label": "linear SNR (S/N)"}], "functions": [{"expr": "x*log2(1 + snr)", "label": "C = B log2(1+SNR)"}]}
```

```matlab
B = 20e6; SNR_dB = 30;
SNR = 10^(SNR_dB/10);
C = B*log2(1 + SNR);          % ~ 199 Mbit/s
```

```python
import numpy as np
B, SNR_dB = 20e6, 30
SNR = 10**(SNR_dB/10)
C = B*np.log2(1 + SNR)        # ~ 199 Mbit/s
```

> **Practical insight:** every "Gbps" headline is a race toward Shannon. Modern
> LDPC and polar codes get within a fraction of a dB of $C$ -- the gap that took
> 50 years to close.

**Next:** squeezing the source down to its entropy -- source coding.

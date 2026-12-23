# Channel capacity & Shannon's theorem

**Capacity** $C$ is the largest mutual information any input distribution can wring
out of a channel — the absolute ceiling on reliable bits per use:

$$C = \max_{p(x)} I(X;Y).$$

**Shannon's noisy-channel coding theorem** (1948) is the stunning result: for *any*
rate $R < C$ there exist codes with arbitrarily small error probability, and for
$R > C$ reliable communication is impossible. Capacity is a hard wall — but below
it, perfection is achievable in principle.

For the band-limited Gaussian channel, the **Shannon–Hartley** law gives capacity
from bandwidth $B$ and signal-to-noise ratio:

$$C = B\,\log_2\!\left(1 + \mathrm{SNR}\right).$$

Capacity grows only **logarithmically** with SNR — diminishing returns from raw
power, which is why coding (not just more watts) matters:

```plot
{"title": "Capacity per Hz vs SNR (Shannon–Hartley)", "xLabel": "SNR (linear)", "yLabel": "C/B = log2(1 + SNR) (bits/s/Hz)", "xRange": [0, 30], "yRange": [0, 5.5], "functions": [{"expr": "log2(1 + x)", "label": "log2(1 + SNR)", "color": "#2563eb"}], "points": [{"x": 1, "y": 1, "label": "SNR = 1 → 1 bit/s/Hz", "color": "#dc2626", "size": 6}]}
```

Shannon's theorem launched the search for codes that approach $C$ — a search this
track follows all the way to the capacity-approaching codes of the Advanced course.

**Next:** squeezing redundancy out — source coding.

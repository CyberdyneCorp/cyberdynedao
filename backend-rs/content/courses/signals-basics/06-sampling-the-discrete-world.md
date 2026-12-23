# Sampling & the discrete world

Computers can't store $x(t)$ for every instant — they store **samples** taken
every $T_s$ seconds at rate $f_s = 1/T_s$:

$$x[n] = x(n T_s).$$

```plot
{"title": "Sampling a 3 Hz sine", "xLabel": "t (s)", "yLabel": "x", "xRange": [0, 1], "yRange": [-1.3, 1.3], "grid": true, "functions": [{"expr": "sin(2*pi*3*x)", "label": "x(t)", "color": "#94a3b8"}], "series": [{"points": [[0, 0], [0.083, 1], [0.167, 0], [0.25, -1], [0.333, 0], [0.417, 1], [0.5, 0], [0.583, -1], [0.667, 0], [0.75, 1], [0.833, 0], [0.917, -1], [1, 0]], "label": "samples (fs=12)", "color": "#dc2626"}]}
```

## How fast must you sample? Nyquist

The **Nyquist-Shannon theorem**: to capture a signal whose highest frequency is
$f_{max}$, sample at

$$f_s > 2 f_{max}.$$

Sample too slowly and high frequencies masquerade as low ones — **aliasing**
(the wagon-wheel effect in old films, where spokes appear to spin backwards).
CD audio uses $f_s = 44.1\,\text{kHz}$ to cover the $\sim 20\,\text{kHz}$ limit
of human hearing.

```matlab
fs = 1000; t = 0:1/fs:1;         % 1 kHz sampling
x  = sin(2*pi*50*t);             % 50 Hz tone -> fine (1000 > 2*50)
```

```python
import numpy as np
fs = 1000
t  = np.arange(0, 1, 1/fs)
x  = np.sin(2*np.pi*50*t)        # 50 Hz tone -> fine (1000 > 2*50)
```

> Rule of thumb: pick $f_s$ at least **2x** (in practice 5-10x) your highest
> frequency of interest, and filter out anything above $f_s/2$ *before*
> sampling (an anti-aliasing filter).

**Next:** put it together — synthesize and plot a real signal yourself.

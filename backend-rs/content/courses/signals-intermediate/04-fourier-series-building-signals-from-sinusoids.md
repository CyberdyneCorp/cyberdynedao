# Fourier series: building signals from sinusoids

**Fourier's idea:** any periodic signal is a sum of sinusoids at multiples
(**harmonics**) of its fundamental frequency. A square wave, for instance, is

$$x(t) = \frac{4}{\pi}\sum_{k=1,3,5,\dots} \frac{1}{k}\sin(2\pi k f_0 t).$$

Add more harmonics and the sum sharpens toward the square. Drag $N$:

```plot
{"title": "Square wave from N odd harmonics", "xLabel": "t", "yLabel": "x(t)", "xRange": [0, 2], "yRange": [-1.4, 1.4], "grid": true, "controls": [{"name": "N", "range": [1, 11], "value": 1, "label": "harmonics (odd k up to)"}], "functions": [{"expr": "(4/pi)*( sin(2*pi*x) + (N>=3)*sin(2*pi*3*x)/3 + (N>=5)*sin(2*pi*5*x)/5 + (N>=7)*sin(2*pi*7*x)/7 + (N>=9)*sin(2*pi*9*x)/9 + (N>=11)*sin(2*pi*11*x)/11 )", "label": "partial sum"}]}
```

The little overshoot at the edges that never quite goes away is the **Gibbs
phenomenon**.

## The takeaway: the spectrum

If a signal is a sum of sinusoids, the most natural way to describe it is by
**how much of each frequency** it contains — its **spectrum**. A pure 5 Hz tone
is a single spike at 5 Hz; a square wave is spikes at $f_0, 3f_0, 5f_0,\dots$
with shrinking heights.

```matlab
% Fourier coefficients of a square wave (odd harmonics, 1/k):
k = 1:2:11;  ak = (4/pi)./k;
```

```python
import numpy as np
k  = np.arange(1, 12, 2)         # 1,3,5,...
ak = (4/np.pi)/k                 # coefficient sizes
```

**Next:** computing the spectrum of *any* signal — the Fourier transform.

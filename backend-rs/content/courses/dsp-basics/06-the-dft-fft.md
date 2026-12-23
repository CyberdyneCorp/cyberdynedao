# The DFT & FFT

To see a signal's **frequency content** on a computer, we use the **Discrete
Fourier Transform (DFT)**. Given $N$ samples $x[n]$, it produces $N$ complex
**frequency bins** $X[k]$:

$$X[k] = \sum_{n=0}^{N-1} x[n]\,e^{-j 2\pi k n / N}, \qquad k = 0,\dots,N-1.$$

Each bin $k$ measures **how much** of the complex sinusoid at frequency
$f_k = k\,f_s/N$ is present (magnitude) and its **phase**. The DFT is exactly the
z-transform sampled at $N$ equally spaced points on the unit circle.

## Bins and frequency resolution

The mapping from bin index to real frequency is the thing to internalise:

$$f_k = k\,\frac{f_s}{N}, \qquad \Delta f = \frac{f_s}{N}.$$

- **Bin spacing** $\Delta f = f_s/N$ is your **frequency resolution**: collect
  more samples (bigger $N$, longer record) for finer resolution.
- Bins $0 \dots N/2$ are the positive frequencies up to $f_s/2$ (Nyquist); the
  upper half mirrors them for a real signal.
- Bin 0 is the **DC** (average) component.

A single sinusoid that lands exactly on a bin gives one clean spike. Slide a
tone's frequency across bins to see the spike move and (off-bin) smear:

```plot
{"title": "DFT magnitude of a tone vs frequency (slide the tone, fs = 64)", "xLabel": "frequency bin k", "yLabel": "|X[k]| (approx)", "xRange": [0, 32], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "k0", "range": [2, 28], "value": 8, "label": "tone bin k0"}], "functions": [{"expr": "abs(sin(pi*(x-k0)+0.0001)/(pi*(x-k0)/1+0.0001))/1", "label": "|X[k]| (sinc-like)"}]}
```

## Why the FFT changed the world

A direct DFT costs $O(N^2)$ multiplications - hopeless for big $N$. The **Fast
Fourier Transform (FFT)** computes the *same* result in $O(N \log N)$ by
recursively splitting the sum (Cooley-Tukey, 1965). For $N = 2^{20}$ that is the
difference between a million-fold more work and a fraction of a second.

```plot
{"title": "Why the FFT matters: N^2 vs N log2 N operations", "xLabel": "transform size N", "yLabel": "operations (relative)", "xRange": [2, 64], "yRange": [0, 600], "grid": true, "functions": [{"expr": "x^2/4", "label": "direct DFT ~ N^2", "color": "#dc2626"}, {"expr": "x*log2(x)", "label": "FFT ~ N log2 N", "color": "#16a34a"}]}
```

The FFT is the engine behind audio spectrum analysers, MP3/JPEG compression, OFDM
in WiFi and 5G, MRI reconstruction, and fast convolution (filter via
$Y[k] = H[k]X[k]$ then inverse-FFT).

```matlab
fs = 1000; N = 256;
n  = 0:N-1;
x  = sin(2*pi*50*n/fs);           % 50 Hz tone
X  = fft(x);                      % length-N FFT
f  = (0:N-1)*fs/N;                % bin frequencies
mag = abs(X)/N;
```

```python
import numpy as np
fs, N = 1000, 256
n = np.arange(N)
x = np.sin(2*np.pi*50*n/fs)       # 50 Hz tone
X = np.fft.fft(x)                 # length-N FFT
f = np.arange(N)*fs/N             # bin frequencies
mag = np.abs(X)/N
```

> **Practical insight:** want finer resolution? **Record longer** (bigger $N$),
> do not just sample faster - resolution is $f_s/N$, and a higher $f_s$ with the
> same $N$ spreads the *same* number of bins over a wider range. Use a power-of-2
> $N$ so the FFT is fastest.

**Next:** the messy reality of real signals - windowing and leakage.

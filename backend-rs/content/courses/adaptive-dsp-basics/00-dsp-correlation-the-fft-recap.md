# DSP, correlation & the FFT recap

Before a filter can *adapt*, we need the fixed tools it adapts. This course
assumes the [[Digital Signal Processing]] basics; here is the slice we lean on.

**Discrete signals & LTI filters.** A signal is a sequence $x[n]$. A linear
time-invariant filter is fully described by its impulse response $h[n]$, and its
output is the **convolution**

$$y[n] = \sum_{k} h[k]\,x[n-k].$$

An **FIR filter** of length $M$ just weights the last $M$ inputs:
$y[n] = \sum_{k=0}^{M-1} w_k\,x[n-k] = \mathbf{w}^\mathsf{T}\mathbf{x}[n]$. Adaptive
filters are almost always FIR, because the weights $\mathbf{w}$ are exactly what
we will *learn*.

**Correlation.** The **cross-correlation** $r_{xy}[\ell]=\mathbb{E}\{x[n]\,y[n-\ell]\}$
measures how much two signals line up at lag $\ell$; the **autocorrelation**
$r_{xx}[\ell]$ is a signal with itself. Correlation is the language of optimal
filtering — the normal equations are built entirely from $r_{xx}$ and $r_{xy}$.

**The FFT.** The Discrete Fourier Transform turns $N$ samples into $N$ frequency
bins, $X[k]=\sum_n x[n]e^{-j2\pi kn/N}$, and the **FFT** computes it in
$O(N\log N)$. We use it to *look at* what a signal and a filter do in frequency —
e.g. the magnitude response of a length-$M$ moving-average filter, whose nulls
march across the band:

```plot
{"title": "Magnitude response of a length-M moving-average FIR filter", "xLabel": "normalized frequency (×π rad/sample)", "yLabel": "|H|", "xRange": [0.01, 3.14], "yRange": [0, 1.05], "controls": [{"name": "M", "range": [2, 12], "value": 5, "step": 1, "label": "filter length M"}], "functions": [{"expr": "abs(sin(M*x/2)/(M*sin(x/2)))", "label": "|H(ω)|", "color": "#2563eb"}]}
```

That $\dfrac{\sin(M\omega/2)}{M\sin(\omega/2)}$ shape — a **Dirichlet kernel** —
reappears as an array beam pattern later in the course; spatial and temporal
processing share the same mathematics.

**Next:** random signals and their power spectra.

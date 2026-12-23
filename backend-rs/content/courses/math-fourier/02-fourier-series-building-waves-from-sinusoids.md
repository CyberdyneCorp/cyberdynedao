# Fourier series: building waves from sinusoids

**Fourier's idea:** *any* periodic signal is a sum of sinusoids — a fundamental
plus its **harmonics** (integer multiples of the base frequency):

$$x(t) = a_0 + \sum_{k=1}^{\infty} \big(a_k\cos k\omega t + b_k\sin k\omega t\big).$$

A square wave, for instance, is built from the **odd** harmonics:

$$\text{square}(t) = \frac{4}{\pi}\left(\sin t + \tfrac{1}{3}\sin 3t + \tfrac{1}{5}\sin 5t + \cdots\right).$$

Add harmonics one at a time and watch the corners sharpen into a square (the
little overshoot at the edges that never quite goes away is the **Gibbs
phenomenon**):

```plot
{"title": "A square wave from sine harmonics", "xLabel": "x", "yLabel": "sum", "xRange": [-3.14, 9.42], "yRange": [-1.5, 1.5], "controls": [{"name": "N", "range": [1, 6], "value": 1, "step": 1, "label": "number of harmonics"}], "functions": [{"expr": "1.273*(sin(x) + if(N>=2,1,0)*sin(3*x)/3 + if(N>=3,1,0)*sin(5*x)/5 + if(N>=4,1,0)*sin(7*x)/7 + if(N>=5,1,0)*sin(9*x)/9 + if(N>=6,1,0)*sin(11*x)/11)", "label": "partial sum", "color": "#2563eb"}]}
```

The coefficients $a_k, b_k$ say *how much* of each harmonic is present — that list
of amounts is the signal's **spectrum**. This is exactly how a synthesizer builds
timbres and how an instrument's tone is its mix of harmonics.

**Next:** the spectrum as a transform — time ↔ frequency.

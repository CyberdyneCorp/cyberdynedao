# Amplitude modulation (AM) basics

In **amplitude modulation** the message rides on the *amplitude* of the carrier.
Standard (full-carrier) AM is

$$s(t) = A_c\,[\,1 + \mu\,m_n(t)\,]\cos(2\pi f_c t),$$

where $m_n(t)$ is the message scaled to peak $\pm 1$ and $\mu$ is the
**modulation index**. The carrier's envelope traces out $1 + \mu m_n(t)$ — the
message is literally the outline of the waveform. Below, a sinusoidal message
shapes a faster carrier:

```plot
{"title": "AM waveform: message rides the carrier envelope", "xLabel": "time t", "yLabel": "s(t)", "xRange": [0, 6.28], "yRange": [-2.2, 2.2], "controls": [{"name": "mu", "range": [0, 1], "value": 0.5, "label": "modulation index μ"}], "functions": [{"expr": "(1 + mu*sin(2*x))*sin(20*x)", "label": "AM signal s(t)", "color": "#2563eb"}, {"expr": "1 + mu*sin(2*x)", "label": "envelope 1 + μ·m(t)", "color": "#dc2626"}]}
```

In the frequency domain, multiplying by $\cos(2\pi f_c t)$ **shifts** the message
spectrum up to sit around $f_c$. A single message tone at $f_m$ produces three
lines: the **carrier** at $f_c$ and two **sidebands** at $f_c \pm f_m$:

```plot
{"title": "AM spectrum: carrier plus upper and lower sidebands", "xLabel": "frequency f", "yLabel": "magnitude", "xRange": [0, 12], "yRange": [0, 1.1], "points": [{"x": 6, "y": 1, "label": "carrier fc", "color": "#dc2626", "size": 7}, {"x": 5, "y": 0.4, "label": "LSB fc − fm", "color": "#2563eb", "size": 6}, {"x": 7, "y": 0.4, "label": "USB fc + fm", "color": "#2563eb", "size": 6}]}
```

So AM of a message of bandwidth $B$ takes up $2B$ of spectrum — twice the
message bandwidth. The big upside: it is trivially cheap to **demodulate** (the
envelope detector, two lessons on). The downside: most transmitted power sits in
the carrier, which conveys no information.

**Next:** drop the carrier — DSB-SC.

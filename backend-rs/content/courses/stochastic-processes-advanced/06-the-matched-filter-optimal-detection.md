\
# The matched filter & optimal detection

Given a known pulse $s(t)$ buried in additive **white** Gaussian noise of PSD
$N_0/2$, which linear filter maximises the output **signal-to-noise ratio** at
the sampling instant? The answer is the **matched filter**:

$$h(t) = s(T - t), \qquad H(f) = S^*(f)\,e^{-j 2\pi f T}.$$

It is the time-reversed, delayed copy of the signal. The peak SNR it achieves
depends only on the signal **energy** $E = \int s^2(t)\,dt$, not the pulse shape:

$$\left(\frac{S}{N}\right)_{\max} = \frac{2E}{N_0}.$$

Equivalently the matched filter **correlates** the received waveform against the
known template. This sets up **optimal detection**: with two equally likely
signals $s_0, s_1$ in Gaussian noise, the minimum-error rule compares against a
threshold midway between them, and the bit-error probability is

$$P_e = Q\!\left(\frac{d}{2\sigma}\right),$$

a $Q$-function of the distance $d$ between the signal points over the noise
$\sigma$. More separation or less noise drives $P_e$ down fast:

```plot
{"title": "Detection error vs signal separation d/(2σ)", "xLabel": "d/(2σ)", "yLabel": "error probability P_e", "xRange": [0, 5], "yRange": [0, 0.55], "functions": [{"expr": "0.5*exp(-x^2/2)", "label": "P_e ≈ Q(d/2σ)", "color": "#dc2626"}], "points": [{"x": 0, "y": 0.5, "label": "no separation: P_e = 0.5", "color": "#2563eb", "size": 6}]}
```

```mermaid
flowchart LR
  R["Received r(t) = s(t) + noise"] --> M["Matched filter h(t)=s(T-t)"]
  M --> S["Sample at t = T"]
  S --> D["Compare to threshold"]
  D --> O["Decision"]
```

**Next:** estimating a signal, not just detecting it — Wiener filtering.

# Beamforming: delay-and-sum & the beam pattern

A **beamformer** weights and sums the sensor outputs, $y[n]=\mathbf{w}^\mathsf{H}\mathbf{x}[n]$,
to listen preferentially in one direction. The simplest choice — **delay-and-sum
(DAS)** — aligns the sensors for a **look direction** $\theta_0$ by setting
$\mathbf{w}=\mathbf{a}(\theta_0)/N$. Signals from $\theta_0$ add coherently;
everything else partially cancels.

**The beam pattern.** Steer to broadside ($\theta_0=0$) and the array response
versus angle is the familiar **array factor** — the spatial Dirichlet kernel from
the FFT recap:

$$\big|B(\theta)\big| = \frac1N\left|\frac{\sin(N\psi/2)}{\sin(\psi/2)}\right|,\qquad \psi=\tfrac{2\pi d}{\lambda}\sin\theta.$$

It has a **mainlobe** pointing at the look direction, **nulls**, and **sidelobes**.
Add sensors ($N$) and the mainlobe narrows — sharper spatial focus and finer
resolution. Slide $N$:

```plot
{"title": "Delay-and-sum beam pattern |B|: more sensors N ⇒ narrower mainlobe", "xLabel": "spatial angle variable ψ", "yLabel": "|array factor|", "xRange": [-3.14, 3.14], "yRange": [0, 1.05], "controls": [{"name": "N", "range": [2, 12], "value": 6, "step": 1, "label": "number of sensors N"}], "functions": [{"expr": "abs(sin(N*x/2)/(N*sin(x/2)))", "label": "|B(ψ)|", "color": "#2563eb"}]}
```

**Mainlobe vs sidelobes.** Narrow mainlobe = good resolution; low sidelobes = good
rejection of off-axis interference. Uniform weights give the narrowest mainlobe but
high (−13 dB) sidelobes. **Tapering / windowing** the weights (Hamming, Chebyshev —
the same windows used on the FFT) trades a slightly wider mainlobe for *much* lower
sidelobes.

**Steering.** To look at $\theta_0$, multiply each weight by the steering vector
$\mathbf{a}(\theta_0)$ — this **electronically steers** the beam with no moving
parts (phased-array radar, 5G beamforming, ultrasound, sonar).

DAS is robust and cheap but **data-independent**: its sidelobes sit wherever the
geometry puts them, even if a strong interferer happens to land on one. The fix is
to let the *data* shape the pattern.

**Next:** optimal and adaptive beamforming.

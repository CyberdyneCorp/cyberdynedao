\
# AC steady-state & phasors

When a linear circuit is driven by a sinusoid for a long time, every voltage and
current settles into a sinusoid at the **same frequency** $\omega$ — only the
**amplitude** and **phase** differ. This is the **AC steady state**, and the
trick that tames it is the **phasor**.

A sinusoid

$$v(t) = V_m\cos(\omega t + \phi)$$

is represented by the complex **phasor** $\mathbf{V} = V_m\,e^{j\phi} = V_m\angle\phi$,
which strips away the common $\cos\omega t$ and keeps only amplitude and phase. A
**leading** or **lagging** phase shows up as a horizontal shift of the waveform.
Slide the phase and watch the red wave slide relative to the reference:

```plot
{"title": "Same frequency, shifted phase: v(t) = cos(ωt + φ)", "xLabel": "ωt (rad)", "yLabel": "amplitude", "xRange": [0, 12.6], "yRange": [-1.5, 1.5], "controls": [{"name": "phi", "range": [-3.14, 3.14], "value": 1, "label": "phase φ (rad)"}], "functions": [{"expr": "cos(x)", "label": "reference cos(ωt)", "color": "#2563eb"}, {"expr": "cos(x + phi)", "label": "cos(ωt + φ)", "color": "#dc2626"}]}
```

The payoff: with phasors, the calculus of $d/dt$ becomes **algebra**. A
derivative $d/dt$ turns into multiplication by $j\omega$, so the differential
equations of AC circuits collapse into ordinary complex algebra — exactly like
the DC resistive case, but with complex numbers.

**Next:** the AC version of resistance — impedance and admittance.

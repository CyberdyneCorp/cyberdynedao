\
# Practical issues: noise, tolerance & GBW limits

The textbook filter is ideal; the bench one is not. Three effects dominate.

**Noise.** Every resistor adds thermal (Johnson) noise $\overline{v_n^2}=4kTR\,\Delta f$
and the op-amp adds its own; high-Q stages **amplify noise near $\omega_0$**.
Keep resistor values moderate and avoid stacking gain in early stages.

**Tolerance.** As in the Intermediate course, part spread shifts $\omega_0$ and
$Q$; **Monte-Carlo** the design and budget margin into the spec.

**Gain-bandwidth (GBW).** A real op-amp's open-loop gain falls with frequency.
Once the required closed-loop gain approaches the op-amp's available gain, the
stage's actual $Q$ and $\omega_0$ drift — a stage designed for $f_0$ misbehaves
when $f_0$ is a non-negligible fraction of **GBW**. A useful rule of thumb is to
keep GBW well above $Q^2 \times f_0$. The realised $\omega_0$ sagging as the
design frequency approaches the op-amp's GBW:

```plot
{"title": "Realised ω₀ sags as f₀ approaches the op-amp GBW", "xLabel": "f₀ / GBW", "yLabel": "realised ω₀ / ideal", "xRange": [0, 0.5], "yRange": [0, 1.1], "functions": [{"expr": "1/(1+2*x)", "label": "ω₀ degradation", "color": "#dc2626"}], "points": [{"x": 0, "y": 1, "label": "ideal", "color": "#16a34a", "size": 6}]}
```

The practical design loop that wraps the ideal recipe:

```mermaid
flowchart LR
    DES([ideal design]) --> CHK{noise, tolerance, GBW OK?}
    CHK -- no --> ADJ[raise GBW / tighten parts / rescale impedances]
    ADJ --> DES
    CHK -- yes --> BUILD([build & verify])
```

Mastering filters means respecting these limits as much as the math: choose the
right op-amp, the right impedance level and the right part grade, and the elegant
$H(s)$ on paper survives contact with the real world.

**Next:** test what you have learned.

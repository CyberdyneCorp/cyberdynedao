
# Forced vibration and resonance, intuitively

Drive the SDOF system with a harmonic force $F(t)=F_0\cos(\omega t)$. After transients die out, the mass settles into **steady-state** motion at the *driving* frequency $\omega$, not its own $\omega_n$:
$$x_{ss}(t)=X\cos(\omega t-\phi).$$
The steady amplitude depends on the frequency ratio $r=\omega/\omega_n$. When $r\approx 1$ the force pushes in step with the motion and amplitude balloons — this is **resonance**. Only damping keeps it finite; at $r=1$ the dynamic amplification is roughly $1/(2\zeta)$.

Think of pushing a swing: shove at the swing's own rhythm and small pushes build huge arcs; shove too fast or too slow and little happens. The whole job of vibration engineering is to keep operating frequencies away from $\omega_n$, or to add damping when you cannot.

```plot
{"title": "Amplification vs frequency ratio (zeta=0.1)", "xLabel": "r = omega/omega_n", "yLabel": "X / X_static", "xRange": [0,3], "yRange": [0,6], "grid": true, "functions": [{"expr": "1/sqrt((1-x^2)^2 + (0.2*x)^2)", "label": "magnification", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  A[Harmonic force F0 cos wt] --> B[Transient: dies with damping]
  A --> C[Steady state at drive freq w]
  C --> D{r near 1?}
  D -->|yes| E[Resonance: large X]
  D -->|no| F[Modest X]
```

**Next:** check your understanding of the fundamentals.

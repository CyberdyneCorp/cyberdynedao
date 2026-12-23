\
# A complete design example: spec to components

Let us walk a full low-pass design end to end.

**1. Spec.** Passband to $1\,$kHz with $\le 0.5\,$dB ripple is fine; by $4\,$kHz we
need $\ge 40\,$dB attenuation. Phase is not critical.

**2. Choose a family.** Phase doesn't matter and we want a clean passband but a
fairly steep edge → **Butterworth** (or Chebyshev if order must be lower).

**3. Find the order.** For Butterworth, $n \ge \dfrac{\log_{10}\!\big((10^{A_s/10}-1)/(10^{A_p/10}-1)\big)}{2\log_{10}(\omega_s/\omega_p)}$.
With $A_s = 40$, a transition ratio of $4$, this gives $n \approx 4$. A 4th-order
Butterworth meets the spec with margin:

```plot
{"title": "Order-4 Butterworth meets the 40 dB-at-4×ωc spec", "xLabel": "ω/ωc", "yLabel": "|H|", "xRange": [0, 5], "yRange": [0, 1.1], "functions": [{"expr": "1/sqrt(1+x^8)", "label": "Butterworth n=4", "color": "#2563eb"}], "points": [{"x": 1, "y": 0.707, "label": "1 kHz (−3 dB)", "color": "#16a34a", "size": 6}, {"x": 4, "y": 0.0156, "label": "4 kHz (≈ −36 dB)", "color": "#dc2626", "size": 6}]}
```

**4. Pick the topology.** Two **Sallen-Key** second-order sections in cascade,
with the table Q values $Q_1 = 0.541$ and $Q_2 = 1.307$ (the two Butterworth pole
pairs).

**5. Compute components.** Fix the caps, solve $\omega_0 = 1/\sqrt{R_aR_bC_aC_b}$
and the Q expression for the resistors, then round to E-96 values and recheck.

The realised filter:

```mermaid
flowchart LR
    IN([Vin]) --> S1[Sallen-Key LP: 1 kHz, Q=0.541]
    S1 --> S2[Sallen-Key LP: 1 kHz, Q=1.307]
    S2 --> OUT([Vout, 4th-order Butterworth])
```

**6. Verify** with simulation and on the bench over tolerance and temperature.
That sequence — *spec → family → order → topology → components → verify* — is the
universal filter-design recipe.

**Next:** the non-ideal effects that bite in practice.

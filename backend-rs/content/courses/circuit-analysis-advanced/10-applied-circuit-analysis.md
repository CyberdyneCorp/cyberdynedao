\
# Applied circuit analysis

This capstone ties the track together by analysing one circuit several ways and
choosing the right tool for the question asked.

**Case study — a second-order RLC filter driving a load.**

1. **DC bias (resistive).** Open the capacitors, short the inductors, and use
   **nodal/mesh analysis** with **Thevenin** reduction to find the operating
   point — the Basics toolkit.
2. **Frequency response.** Replace elements with phasor impedances
   ($j\omega L$, $1/j\omega C$) and compute the transfer function $H(j\omega)$ to
   find the passband, cutoff and any **resonant** peak — the Intermediate/Advanced
   frequency view.
3. **Transient / stability.** Move to the **Laplace** $s$-domain, read the
   **poles** of $H(s)$, and predict whether the step response is over-,
   critically, or under-damped before simulating.

```mermaid
flowchart TD
  Q["What do I need to know?"] --> DC["Operating point? → nodal/mesh + Thevenin (s=0)"]
  Q --> FR["Filtering / gain vs frequency? → phasors, H(jω), resonance"]
  Q --> TR["Transient / stability? → Laplace H(s), poles & damping"]
```

A worked sanity check: a low-pass output that rolls off past its cutoff. Confirm
the $-3\text{dB}$ point matches the pole you computed (here $\omega_c = 8$):

```plot
{"title": "Applied check: low-pass magnitude, cutoff at ω_c = 8", "xLabel": "ω (rad/s)", "yLabel": "|H(ω)|", "xRange": [0, 40], "yRange": [0, 1.1], "functions": [{"expr": "1/sqrt(1 + (x/8)^2)", "label": "|H(ω)|", "color": "#2563eb"}], "points": [{"x": 8, "y": 0.707, "label": "−3 dB at ω_c = 8", "color": "#dc2626", "size": 7}]}
```

**The throughline:** DC, AC and transient analysis are the *same* linear circuit
seen at $s = 0$, $s = j\omega$, and general $s$. Master the laws once and you read
a circuit in every regime.

**Next:** test what you've learned.

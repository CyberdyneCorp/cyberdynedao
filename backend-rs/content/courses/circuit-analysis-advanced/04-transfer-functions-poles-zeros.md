\
# Transfer functions, poles & zeros

With everything in the $s$-domain, a linear circuit is summarised by its
**transfer function** — output over input, with initial conditions zero:

$$H(s) = \frac{Y(s)}{X(s)} = \frac{N(s)}{D(s)}.$$

It is a ratio of polynomials in $s$. Two sets of numbers tell you almost
everything:

- **Zeros:** roots of $N(s)$ — frequencies where the output is *nulled*.
- **Poles:** roots of $D(s)$ — the circuit's natural frequencies, which set
  stability and transient shape.

**Pole location decides behaviour** (recall $s = \sigma + j\omega$):

- Poles in the **left half-plane** ($\sigma < 0$) → decaying, **stable**.
- Poles on the **imaginary axis** → sustained oscillation.
- Poles in the **right half-plane** ($\sigma > 0$) → growing, **unstable**.

A first-order low-pass $H(s) = 1/(1 + s/\omega_c)$ has a single pole at
$s = -\omega_c$. Its magnitude response is flat in the passband and rolls off
past the **cutoff** $\omega_c$ (here $\omega_c = 5$, the $-3\text{dB}$ point):

```plot
{"title": "First-order low-pass: |H(ω)| with one pole at ω_c = 5", "xLabel": "ω (rad/s)", "yLabel": "|H(ω)|", "xRange": [0, 30], "yRange": [0, 1.1], "functions": [{"expr": "1/sqrt(1 + (x/5)^2)", "label": "|H(ω)| = 1/√(1+(ω/ω_c)²)", "color": "#2563eb"}], "points": [{"x": 5, "y": 0.707, "label": "ω_c → 0.707 (−3 dB)", "color": "#dc2626", "size": 7}]}
```

Reading off poles and zeros lets you sketch the **Bode plot** and judge stability
without solving any differential equation.

**Next:** describing a circuit by its ports — two-port networks.

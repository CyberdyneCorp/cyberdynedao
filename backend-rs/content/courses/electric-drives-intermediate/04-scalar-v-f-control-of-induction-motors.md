# Scalar V/f control of induction motors

The cheapest, most common induction-motor drive is **scalar (V/f) control**. The
synchronous speed is set by the supply frequency,
$\omega_s = 2\pi f / (p/2)$, so to vary speed you vary $f$.

But you cannot vary frequency alone. The stator flux is roughly
$\lambda \approx V/(2\pi f)$. Drop $f$ at fixed $V$ and the flux *soars*,
saturating the iron and overheating the motor. The fix: keep the ratio
**$V/f$ constant**, so flux stays at its rated value across the speed range.

```plot
{"title": "V/f profile: linear region + constant-V field weakening", "xLabel": "frequency f (Hz)", "yLabel": "voltage V (per-unit)", "xRange": [0, 80], "yRange": [0, 1.15], "functions": [{"expr": "0.05 + 0.0158*x", "label": "V/f = const (+ boost)", "color": "#2563eb"}, {"expr": "1", "label": "voltage ceiling", "color": "#94a3b8"}], "points": [{"x": 60, "y": 1.0, "label": "base / rated point", "color": "#dc2626", "size": 7}]}
```

Two regions:

- **Below base speed** — $V$ rises linearly with $f$ to hold $V/f$ constant, so
  flux and available torque stay constant. A small **voltage boost** at low $f$
  compensates the stator resistance drop.
- **Above base speed** — $V$ is clamped at its ceiling, so $V/f$ (and flux) fall.
  This is **field weakening**: speed rises but maximum torque drops, giving a
  constant-power region.

V/f is **open-loop on torque** — simple and robust, great for fans and pumps, but
it has poor dynamic response and weak low-speed torque. For demanding loads you
need current control and, eventually, vector control.

**Next:** building proper current and speed loops.

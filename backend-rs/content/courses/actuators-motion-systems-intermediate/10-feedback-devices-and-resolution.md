
# Feedback devices and resolution

Closed-loop motion is only as good as its **feedback device**. The common
choices:

- **Incremental encoder** — quadrature A/B channels; counts give relative
  position. With $N$ lines, quadrature decoding yields $4N$ counts/rev.
- **Absolute encoder** — reports the true angle at power-up; no homing needed.
- **Resolver** — rugged analog device for harsh/high-temperature environments.

**Resolution** is the smallest commanded increment; **accuracy** is how close
the true position is to commanded; **repeatability** is the spread on returning
to a point. They are different — a high-resolution encoder on a backlashed gear
is precise but inaccurate.

```mermaid
flowchart LR
    ENC[Encoder lines N] --> Q[Quadrature x4]
    Q --> CPR[4N counts/rev]
    CPR --> RES[Linear resolution = lead / 4N]
```

At the load, encoder counts map to distance through the transmission. For a
$2000$-line encoder behind a $5\,$mm-lead ball screw:

$$\text{resolution} = \frac{L}{4N} = \frac{5\ \text{mm}}{8000} = 0.625\ \mu\text{m}$$

```python
lines, lead_mm = 2000, 5.0
counts = 4 * lines
res_um = lead_mm * 1000 / counts
print(f"linear resolution = {res_um:.3f} um/count")  # 0.625 um
```

```plot
{"title": "Linear resolution vs encoder line count (5mm lead)", "xLabel": "encoder lines (k)", "yLabel": "resolution (um)", "xRange": [0.5,5], "yRange": [0,3], "grid": true, "functions": [{"expr": "1.25/x", "label": "resolution = lead/(4N)", "color": "#2563eb"}]}
```

Backlash, lost motion and encoder noise set a practical floor below the
theoretical resolution.

**Next:** check your understanding with a short quiz.

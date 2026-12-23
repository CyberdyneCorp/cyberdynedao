
# What is fluid power? Pascal's law

**Fluid power** transmits energy through a confined, pressurised fluid — oil in
**hydraulics**, compressed air in **pneumatics**. It sits between mechanical and
electrical drives, prized for very high force/torque density and smooth
controllable motion.

The foundation is **Pascal's law**: pressure applied to a confined fluid acts
equally in all directions and transmits undiminished. Since pressure is force per
area, $p = F/A$, a small input force on a small piston balances a large output
force on a large piston:

$$\frac{F_1}{A_1} = p = \frac{F_2}{A_2}\;\Rightarrow\; F_2 = F_1\,\frac{A_2}{A_1}.$$

This is the **hydraulic press / jack** — a force multiplier. The cost is stroke:
the volume pushed in equals the volume pushed out, so $A_1 d_1 = A_2 d_2$ and the
large piston moves less. Work is conserved (ideally).

```plot
{"title": "Output force vs cylinder bore area (p = 10 MPa)", "xLabel": "piston area A (cm^2)", "yLabel": "force F (kN)", "xRange": [0, 100], "yRange": [0, 100], "grid": true, "functions": [{"expr": "x", "label": "F = p A (10 MPa * A)", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  FP["Fluid power"] --> H["Hydraulics: oil, high pressure"]
  FP --> PN["Pneumatics: air, compressible"]
  H --> FD["High force density, stiff"]
  PN --> CL["Clean, fast, springy"]
```

**Next:** the two quantities that run every circuit — pressure and flow.

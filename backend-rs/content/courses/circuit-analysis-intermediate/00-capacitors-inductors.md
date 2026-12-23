\
# Capacitors & inductors

Resistors dissipate energy; **capacitors** and **inductors** *store* it, and
their laws involve the *rate of change* of a signal.

**Capacitor** — stores energy in an electric field. Its charge is $q = Cv$, so

$$i_C = C\,\frac{dv}{dt}, \qquad w_C = \tfrac12 C v^2.$$

A capacitor's voltage **cannot jump** (that would need infinite current). At DC
(nothing changing) $i_C = 0$ — it looks like an **open circuit**.

**Inductor** — stores energy in a magnetic field:

$$v_L = L\,\frac{di}{dt}, \qquad w_L = \tfrac12 L i^2.$$

Dually, an inductor's current cannot jump, and at DC ($di/dt = 0$) it looks like
a **short circuit**.

These are *duals*: swap $v \leftrightarrow i$ and $C \leftrightarrow L$ and one
law becomes the other. The stored-energy curves are both quadratic — doubling the
capacitor voltage (or inductor current) **quadruples** the stored energy:

```plot
{"title": "Stored energy is quadratic (½Cv² and ½Li²)", "xLabel": "v (V) or i (A)", "yLabel": "energy (J)", "xRange": [0, 5], "yRange": [0, 12], "functions": [{"expr": "0.5*1*x^2", "label": "capacitor ½Cv² (C = 1 F)", "color": "#2563eb"}, {"expr": "0.5*0.8*x^2", "label": "inductor ½Li² (L = 0.8 H)", "color": "#dc2626"}]}
```

Because their laws are derivatives, putting capacitors or inductors in a circuit
turns the algebraic equations of resistive circuits into **differential
equations** — that is what the next lessons solve.

**Next:** the simplest dynamics — first-order RC/RL transients.

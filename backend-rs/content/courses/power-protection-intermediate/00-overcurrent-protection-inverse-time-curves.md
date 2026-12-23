# Overcurrent protection & inverse-time curves

The most widespread relay is the **overcurrent relay**: it trips when current
exceeds a **pickup** setting. A plain *definite-time* relay trips after a fixed
delay; far more useful is the **inverse-time** relay, where the trip time **falls
as the current rises** — small overloads are tolerated briefly, big faults are
cleared fast.

The IEC/IEEE standard curves follow

$$t(I) = \mathrm{TMS}\cdot\frac{k}{\left(I/I_p\right)^{n} - 1},$$

where $I_p$ is the pickup current, $\mathrm{TMS}$ is the **time multiplier
setting** (it scales the whole curve up or down), and $(k,n)$ select the curve
shape: **Standard Inverse** ($k{=}0.14,\,n{=}0.02$), **Very Inverse** ($n{=}1$)
and **Extremely Inverse** ($n{=}2$). The $-1$ in the denominator pushes trip time
to infinity as current approaches pickup. Here is the characteristic shape — note
how the steeper curves clear high faults much faster:

```plot
{"title": "Inverse-time overcurrent curves (trip time vs fault current)", "xLabel": "current (multiples of pickup I/Ip)", "yLabel": "trip time (s)", "xRange": [1.2, 12], "yRange": [0, 8], "functions": [{"expr": "3/(x^1 - 1)", "label": "very inverse (n=1)", "color": "#2563eb"}, {"expr": "5/(x^2 - 1)", "label": "extremely inverse (n=2)", "color": "#dc2626"}]}
```

Raising the **TMS** lifts the whole curve (slower); lowering the pickup shifts it
left (more sensitive). These two knobs are exactly what we turn in the next
lesson to make neighbouring relays **coordinate**.

**Next:** grading those curves so the right relay trips first.

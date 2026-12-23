
# Functions, variables and units in biology

A **function** is a rule that assigns exactly one output to each input. In life
sciences we constantly relate one measured quantity to another: bacterial
density $N$ as a function of time $t$, reaction rate $v$ as a function of
substrate concentration $[S]$, or oxygen saturation as a function of partial
pressure. We write $N = f(t)$ and read it as "$N$ depends on $t$".

Two ideas matter from day one. First, the **domain** (allowed inputs) is set by
biology: time and concentration cannot be negative, so $t \geq 0$ and
$[S] \geq 0$. Second, every quantity carries **units**. A rate constant for
first-order decay has units of $1/\text{time}$ (e.g. $\text{h}^{-1}$); a
Michaelis constant $K_m$ has units of concentration (e.g. $\mu M$). Checking
that both sides of an equation share units — **dimensional analysis** — catches
many modelling errors before any data are touched.

The simplest model is **linear**, $y = a x + b$, where $a$ is the slope (change
in $y$ per unit $x$) and $b$ the intercept. A calibration curve relating
absorbance to protein concentration is often treated as linear over a working
range.

```plot
{"title": "Linear calibration: absorbance vs concentration", "xLabel": "concentration (uM)", "yLabel": "absorbance (AU)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "0.08*x + 0.05", "label": "A = 0.08[c] + 0.05", "color": "#2563eb"}]}
```

**Next:** exponential growth and the doubling time of populations.

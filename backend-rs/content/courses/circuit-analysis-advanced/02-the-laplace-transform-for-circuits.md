\
# The Laplace transform for circuits

Phasors handle one steady sinusoid; the **Laplace transform** handles *any* input
(steps, pulses, decaying sinusoids) **and** the initial conditions, in one
framework. It maps a time function to a function of the complex variable
$s = \sigma + j\omega$:

$$F(s) = \int_0^\infty f(t)\,e^{-st}\,dt.$$

The magic is that differentiation becomes multiplication by $s$:

$$\mathcal{L}\!\left\{\frac{df}{dt}\right\} = sF(s) - f(0^-).$$

So the differential equations of a circuit turn into **algebra** in $s$. Each
element gets an **s-domain impedance**, a generalisation of the phasor impedance
with $j\omega \to s$:

$$Z_R = R, \qquad Z_L = sL, \qquad Z_C = \frac{1}{sC}.$$

```mermaid
flowchart LR
  T["Circuit ODE in t (with initial conditions)"] --> L["Laplace: replace d/dt by s"]
  L --> A["Algebraic network in s (Z_R=R, Z_L=sL, Z_C=1/sC)"]
  A --> S["Solve for V(s) / I(s)"]
  S --> I["Inverse-Laplace → response v(t), i(t)"]
```

Note that setting $s = j\omega$ recovers the phasor/AC result, and $s = 0$ (DC)
recovers the resistive case — Laplace contains both as special cases. Solve in
$s$ with ordinary algebra, then inverse-transform (usually by partial fractions)
to get $v(t)$.

**Next:** the ratio that characterises a circuit — the transfer function.

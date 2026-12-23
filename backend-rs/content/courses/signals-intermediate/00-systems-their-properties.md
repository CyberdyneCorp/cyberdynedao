# Systems & their properties

A **system** takes an input signal and produces an output: $y = T\{x\}$. An
amplifier, a room's echo, a moving average — all systems.

```mermaid
flowchart LR
  X["x(t) input"] --> SYS["System T"] --> Y["y(t) output"]
```

Two properties matter most, because together they unlock all the theory:

- **Linear** — scaling and adding inputs scales and adds outputs:
  $T\{a x_1 + b x_2\} = a\,T\{x_1\} + b\,T\{x_2\}$ (superposition).
- **Time-invariant** — delaying the input just delays the output:
  if $x(t)\to y(t)$ then $x(t - t_0) \to y(t - t_0)$.

A system with **both** is **LTI** — *linear, time-invariant* — the class this
whole course is built around.

| Property | Means | Example that fails it |
|----------|-------|------------------------|
| Linear | superposition holds | $y = x^2$ (squaring) |
| Time-invariant | behaviour doesn't drift | $y(t) = t\,x(t)$ |
| Causal | output uses only past/present | an ideal predictor |
| Stable (BIBO) | bounded in -> bounded out | an integrator of a step |

> Why obsess over LTI? Because an LTI system is **completely** described by one
> signal — its impulse response — and its action becomes simple multiplication
> in the frequency domain. That's the next two lessons.

**Next:** the impulse response and convolution.

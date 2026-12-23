\
# Queueing & birth-death processes

A **birth-death process** is a continuous-time Markov chain on the integers
$0, 1, 2, \dots$ where the state (a population, or queue length) moves only to a
neighbour: up by a **birth** at rate $\lambda$, down by a **death** at rate
$\mu$.

```mermaid
stateDiagram-v2
  [*] --> S0
  S0 --> S1: λ
  S1 --> S0: μ
  S1 --> S2: λ
  S2 --> S1: μ
  S2 --> S3: λ
  S3 --> S2: μ
```

The classic **M/M/1 queue** — Poisson (Markov) arrivals at rate $\lambda$,
exponential service at rate $\mu$, one server — is exactly this with constant
rates. Define the **utilisation** $\rho = \lambda/\mu$. For stability we need
$\rho < 1$, and the steady-state queue-length distribution is geometric:

$$\pi_n = (1 - \rho)\,\rho^n, \qquad L = E[\text{in system}] = \frac{\rho}{1 - \rho}.$$

**Little's law** ties average number to average delay: $L = \lambda W$, where $W$
is the mean time in system. The headline behaviour: as $\rho \to 1$ the queue
**blows up** — delay grows without bound long before the server is fully busy:

```plot
{"title": "M/M/1 mean number in system L = ρ/(1-ρ)", "xLabel": "utilisation ρ", "yLabel": "L (jobs in system)", "xRange": [0, 0.95], "yRange": [0, 20], "functions": [{"expr": "x/(1-x)", "label": "L = ρ/(1-ρ)", "color": "#2563eb"}], "points": [{"x": 0.9, "y": 9, "label": "ρ=0.9 ⇒ L=9", "color": "#dc2626", "size": 6}]}
```

This is why systems are sized for headroom: the cost of the last few percent of
utilisation is paid in unbounded delay.

**This completes the track** — from a single random variable to Poisson noise,
Markov queues, physical noise floors and optimal filters.

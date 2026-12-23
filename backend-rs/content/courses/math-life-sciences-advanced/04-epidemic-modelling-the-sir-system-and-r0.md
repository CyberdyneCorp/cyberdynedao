
# Epidemic modelling: the SIR system and R0

Infectious-disease dynamics are captured by **compartmental models**. The
**SIR** model splits a population into **S**usceptible, **I**nfectious and
**R**ecovered:
$$\frac{dS}{dt} = -\beta S I, \quad
\frac{dI}{dt} = \beta S I - \gamma I, \quad
\frac{dR}{dt} = \gamma I$$
Here $\beta$ is the transmission rate and $\gamma$ the recovery rate
(so $1/\gamma$ is the mean infectious period). The pivotal quantity is the
**basic reproduction number** $R_0 = \frac{\beta}{\gamma} S_0$: the expected
number of secondary cases from one infected individual in a fully susceptible
population.

The threshold theorem is sharp: if $R_0 > 1$ an epidemic takes off; if
$R_0 < 1$ it dies out. This also gives the **herd-immunity threshold**: an
epidemic is prevented once a fraction $1 - 1/R_0$ is immune. The infectious
curve typically rises, peaks when $S$ falls to $\gamma/\beta$, then declines —
the "flatten the curve" picture.

```plot
{"title": "Epidemic infectious curve I(t) (schematic)", "xLabel": "time (days)", "yLabel": "infectious fraction I", "xRange": [0, 10], "yRange": [0, 0.5], "grid": true, "functions": [{"expr": "0.5*exp(-(x-5)^2/2)", "label": "epidemic peak then decline", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  S[Susceptible] -->|beta S I| I[Infectious] -->|gamma I| R[Recovered]
```

**Next:** estimating enzyme-kinetics parameters from data.

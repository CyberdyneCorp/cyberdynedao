# Cell growth kinetics (Monod)

A growing culture behaves like an **autocatalytic** reaction: cells make
more cells. In the exponential phase, biomass concentration `X` grows in
proportion to how much biomass is already there:

```text
Exponential growth:

  dX/dt = mu * X        ->      X(t) = X0 * exp(mu * t)

  mu = specific growth rate (per hour)

Doubling time:
  td = ln(2) / mu

Example: mu = 0.5 /h  ->  td = 0.693 / 0.5 = 1.39 h
```

The specific growth rate `mu` is not constant - it depends on how much
**limiting substrate** (often the carbon source) is available. The
**Monod equation** captures this, and looks exactly like Michaelis-Menten:

```text
Monod equation:

           mu_max * S
  mu  =  --------------
            Ks + S

  mu_max = maximum specific growth rate
  Ks     = substrate at which mu = mu_max/2 (saturation constant)
  S      = limiting substrate concentration

At high S, mu -> mu_max (growth is saturated).
At low  S, mu ~ (mu_max/Ks) * S (growth is substrate limited).
```

A batch culture passes through recognizable **phases**: **lag** (cells
adapt), **exponential/log** (`mu` near `mu_max`), **stationary** (substrate
exhausted or inhibitor built up, growth = death), and **death**. Two more
useful numbers: the **yield coefficient** `Yxs` (biomass formed per gram
of substrate consumed) and the specific rates of substrate uptake and
product formation.

```mermaid
graph LR
    LAG["Lag phase adapt"] --> LOG["Exponential phase"]
    LOG --> STAT["Stationary phase"]
    STAT --> DEATH["Death phase"]
    SUB["Substrate S"] --> MU["Monod sets mu"]
    MU --> LOG
```

Worked example: `Yxs` = 0.5 g cells per g glucose, and you consume 40 g/L
of glucose. Biomass produced = 0.5 * 40 = 20 g/L (above the inoculum).

Remember: exponential growth is set by `mu`, and Monod ties `mu` to the
limiting substrate - the master relationship for sizing a fermentation.

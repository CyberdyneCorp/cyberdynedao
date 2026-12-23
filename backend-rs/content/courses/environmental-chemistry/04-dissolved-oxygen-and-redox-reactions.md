# Dissolved oxygen and redox reactions

**Dissolved oxygen (DO)** is the single best indicator of a water body's
health. Fish need roughly 5 mg/L; below about 2 mg/L water is **hypoxic**
and most aquatic life suffers. DO is controlled by a balance: **aeration**
and photosynthesis add oxygen, while **microbial decomposition** of
organic matter consumes it.

The oxygen demand of organic pollution is measured as **BOD** (biochemical
oxygen demand - what microbes consume) and **COD** (chemical oxygen demand
- a stronger chemical oxidation). When sewage enters a river, microbes
oxidise the organic load and draw DO down, forming an **oxygen sag** that
recovers downstream as reaeration catches up.

The classic **Streeter-Phelps** model captures the sag as a competition
between deoxygenation (rate kd) and reaeration (rate kr):

```text
dD/dt = kd*L - kr*D

  D = dissolved-oxygen deficit (saturation minus actual DO), mg/L
  L = remaining BOD in the water, mg/L
  kd = deoxygenation rate constant, per day
  kr = reaeration rate constant, per day

Critical point - where DO is lowest (deficit greatest):
  t_c = 1/(kr - kd) * ln[ (kr/kd) * (1 - D0*(kr - kd)/(kd*L0)) ]

Read it simply: strong BOD (large L, large kd) deepens the sag; fast
reaeration (large kr, e.g. a turbulent shallow reach) fills it back in.
```

Below the surface, once oxygen is exhausted, microbes turn to other
**electron acceptors** in a fixed thermodynamic order - the **redox
ladder**. Each step yields less energy, so the most favourable acceptor is
used first:

```mermaid
graph TD
    O2["Aerobic oxygen respiration"] --> NO3["Nitrate reduction"]
    NO3 --> MN["Manganese reduction"]
    MN --> FE["Iron reduction"]
    FE --> SO4["Sulfate reduction"]
    SO4 --> CH4["Methanogenesis"]
    CH4 --> ANOX["Deep anoxic sediment"]
```

This ladder explains a lot of environmental chemistry: nitrate disappears
before iron does, sulfate reduction produces the rotten-egg smell of
anoxic sediment, and methane forms only when everything else is gone.
CONAMA 357 and US EPA both set minimum DO limits (commonly 5 to 6 mg/L for
healthy freshwater) precisely because DO integrates all of this.

Remember: DO is set by a tug-of-war between decomposition and reaeration;
model the sag with Streeter-Phelps, and remember that anoxic water works
its way down the redox ladder.

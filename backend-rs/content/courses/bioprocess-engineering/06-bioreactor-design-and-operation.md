# Bioreactor design and operation

A **bioreactor** (fermenter) is the vessel that holds the culture under
controlled conditions. The classic industrial design is the **stirred-tank
reactor (STR)**: a cylindrical, jacketed vessel with an impeller, a
**sparger** to bubble in air, **baffles** to prevent swirl, and probes for
**temperature, pH, dissolved oxygen (DO)** and foam. Control loops hold
each variable at setpoint - cooling water in the jacket removes metabolic
heat, acid/base pumps hold pH, an antifoam pump breaks foam.

There are three ways to **operate** it:

- **Batch** - load medium and inoculum, run to completion, harvest. Simple
  and easy to keep sterile, but productivity is limited and substrate can
  be inhibitory at high starting concentration.
- **Fed-batch** - start with a small charge and **feed** substrate slowly
  during the run. This keeps the sugar low, avoids overflow metabolism
  (e.g. acetate in *E. coli*, the Crabtree effect in yeast), and reaches
  high cell densities. It is the workhorse of industry.
- **Continuous (chemostat)** - feed fresh medium and withdraw broth at the
  same rate. At steady state the **dilution rate** `D = F/V` sets the
  growth rate: `mu = D`. Great for study and some bulk products, but harder
  to keep sterile and stable for long runs.

```text
Chemostat steady state:

  D = F / V         (dilution rate, per hour)
  At steady state:  mu = D

  Washout when D > mu_max (cells leave faster than they grow).

Example: F = 2 L/h into V = 10 L  ->  D = 0.2 /h, so mu = 0.2 /h
         If mu_max = 0.5 /h, D = 0.2 is safely below washout.
```

```mermaid
graph TD
    FEED["Sterile medium feed"] --> TANK["Stirred tank reactor"]
    AIR["Air via sparger"] --> TANK
    TANK --> IMP["Impeller mixes"]
    JACKET["Cooling jacket"] --> TANK
    PROBE["pH DO temperature probes"] --> CTRL["Control loops"]
    CTRL --> TANK
    TANK --> HARVEST["Harvest broth"]
```

Remember: the stirred tank is the standard vessel; batch, fed-batch and
continuous are the three operating modes, and fed-batch dominates industry
because it controls substrate and reaches high cell density.

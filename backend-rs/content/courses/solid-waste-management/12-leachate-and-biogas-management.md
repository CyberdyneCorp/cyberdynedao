# Leachate and biogas management

A landfill is a slow biological reactor, and it produces two things that
must be captured and treated: **leachate** (contaminated liquid) and
**landfill gas** (biogas).

**Leachate** (chorume) forms when rainwater percolates through the waste,
dissolving and carrying contaminants. It is a difficult effluent: very high
**BOD** and **COD**, ammonia nitrogen, salts and heavy metals. Its
character changes with age - young landfills give acidic, high-BOD leachate;
old ones give lower-BOD, high-ammonia leachate. Treatment therefore
combines steps: **biological** (aerated lagoons, activated sludge, or
recirculation back through the waste), **physico-chemical** (coagulation,
air stripping for ammonia), and often **membranes** (reverse osmosis) for
polishing before discharge, which must meet **CONAMA 430** limits.

A water balance predicts how much leachate to expect - the rain that
infiltrates minus what runs off or evaporates:

```text
Leachate generation (rational / water-balance estimate)
  Percolation P = C x I x A
    C = infiltration coefficient (fraction reaching waste), 0.30
    I = rainfall intensity, 1200 mm/year = 1.2 m/year
    A = open landfill area, 50_000 m2

  P = 0.30 x 1.2 x 50_000 = 18_000 m3/year
    ~ 49 m3/day of leachate to collect and treat

Reducing exposed area (capping, good drainage) shrinks C x A and so P.
```

**Landfill gas** is produced as the buried organic fraction decomposes
anaerobically. It is roughly **half methane (CH4) and half CO2**. Methane
is a potent greenhouse gas - about **28 times** the warming potential of
CO2 over 100 years (IPCC) - so it must not simply escape. Options, best
first:

- **Energy recovery** - collect the gas and burn it in engines or turbines
  for electricity (a landfill-gas-to-energy project, often a carbon-credit
  earner).
- **Flaring** - if energy use is not viable, flare it: burning CH4 to CO2
  cuts the climate impact roughly 28-fold.
- **Never vent raw** - releasing methane directly is the worst option.

```mermaid
graph TD
    WASTE["Decomposing waste"] --> LEACH["Leachate liquid"]
    WASTE --> GAS["Landfill gas methane and CO2"]
    LEACH --> BIO["Biological treatment"]
    BIO --> MEMB["Membrane polishing"]
    MEMB --> DISCHARGE["Discharge within CONAMA limits"]
    GAS --> ENERGY["Energy recovery engines"]
    GAS --> FLARE["Flare if no energy use"]
```

Remember: a landfill keeps working for decades after it closes. Capturing
and treating its **leachate** protects water; capturing its **methane** for
energy or flaring protects the climate - both are required, not optional.

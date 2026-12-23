# Natural gas processing

Crude is not the only feedstock. **Natural gas** - mostly **methane**
with heavier hydrocarbons and impurities - is both a fuel and a rich
source of petrochemical feed. Raw gas from the well must be processed
before it can enter a pipeline or a plant.

Raw gas contains **acid gases** (hydrogen sulfide, carbon dioxide),
**water**, and **natural gas liquids (NGLs)** - ethane, propane, butanes
and heavier. Processing removes what must go and recovers what is
valuable, in a standard order:

- **Acid gas removal** (sweetening) - amine units (MEA, MDEA) absorb H2S
  and CO2; the H2S feeds a Claus sulfur plant. Untreated H2S is toxic and
  corrosive and CO2 has no heating value.
- **Dehydration** - glycol (TEG) contactors remove water so it cannot
  form solid **hydrates** or corrode the pipeline.
- **NGL recovery** - a **cryogenic turboexpander** chills the gas to
  around minus 90 degrees Celsius so ethane and heavier condense and are
  separated. The remaining lean gas (mostly methane) meets pipeline spec.
- **Fractionation** - the recovered NGL is split into ethane (steam-cracker
  feed), propane and butane (LPG), and natural gasoline.

A first-pass gas balance shows why recovery matters:

```text
Raw gas basis: 100 mol
  Methane (C1)   88 mol   -> lean pipeline gas / fuel
  Ethane (C2)     6 mol   -> ethylene feedstock (steam cracker)
  Propane (C3)    3 mol   -> LPG
  Butanes (C4)    2 mol   -> LPG / alkylation feed
  CO2 + H2S       1 mol   -> removed (sulfur to Claus)

NGL recovered = C2 + C3 + C4 = 11 mol per 100 mol raw gas
```

Where gas is stranded far from market, it is chilled to about minus 162
degrees Celsius into **Liquefied Natural Gas (LNG)** for shipping, or
converted chemically via **gas-to-liquids** or to methanol and ammonia.

```mermaid
graph TD
    RAW["Raw natural gas"] --> AMINE["Amine acid gas removal"]
    AMINE --> H2S["Hydrogen sulfide to Claus"]
    AMINE --> DEHY["Glycol dehydration"]
    DEHY --> CRYO["Cryogenic NGL recovery"]
    CRYO --> LEAN["Lean pipeline gas methane"]
    CRYO --> NGL["Natural gas liquids"]
    NGL --> FRAC["Fractionation to ethane propane butane"]
```

Remember: gas processing sweetens (amine), dries (glycol), then recovers
NGLs cryogenically. Methane becomes pipeline gas or LNG; the ethane and
LPG it carries are prime petrochemical and fuel feedstocks.

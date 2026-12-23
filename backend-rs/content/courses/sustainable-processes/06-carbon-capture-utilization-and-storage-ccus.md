# Carbon capture, utilization and storage (CCUS)

For emissions you cannot avoid - concentrated process stacks, cement, blue
hydrogen - you **capture** the CO2 and either **use** it or **store** it
underground. Three capture architectures:

- **Post-combustion** - scrub CO2 from flue gas after burning. Most
  retrofittable; the workhorse solvent is **aqueous amine (MEA)**.
- **Pre-combustion** - convert fuel to H2 and CO2 first, capture the CO2
  before combustion (as in blue H2).
- **Oxy-fuel** - burn in pure oxygen so the flue gas is mostly CO2 and water,
  easy to separate.

The dominant post-combustion method is **chemical absorption**: flue gas
contacts an amine solution in an absorber; the rich solvent is heated in a
**stripper** to release pure CO2 and regenerate the amine. The catch is the
**regeneration energy** - boiling the solvent back is the main cost.

```text
Reversible amine reaction (absorb cold, release hot):
    CO2 + 2 R-NH2  <-->  R-NH-COO(-) + R-NH3(+)

Capture rate and energy penalty:
    captured = flue_CO2 * capture_efficiency
    reboiler_duty = captured * q_regen        [GJ]
      MEA q_regen ~ 3.6 GJ per tonne CO2

Worked example (per hour):
    flue_CO2 = 100 t/h, efficiency = 0.90
    captured = 90 t/h
    reboiler_duty = 90 * 3.6 = 324 GJ/h of low-pressure steam
```

That steam is energy diverted from the plant - the **energy penalty**, why
capture is expensive. **Utilization** turns CO2 into products (methanol via
green H2, building aggregates, urea, e-fuels); **storage** injects it into
deep saline aquifers or depleted reservoirs under a caprock, monitored to ISO
27914 geological-storage practice.

```mermaid
graph LR
    FLUE["Flue gas with CO2"] --> ABS["Amine absorber"]
    ABS --> CLEAN["Cleaned gas to stack"]
    ABS --> RICH["Rich solvent"]
    RICH --> STRIP["Stripper with reboiler heat"]
    STRIP --> CO2["Pure CO2 stream"]
    STRIP --> LEAN["Lean solvent recycled"]
    CO2 --> USE["Utilization e-fuels or urea"]
    CO2 --> STORE["Geological storage"]
```

Remember: capture is a **separation** problem dominated by regeneration
energy; the CO2 then goes to **use** (a product) or **storage** (deep
geology) - and the economics hinge on that energy penalty versus the carbon
price.

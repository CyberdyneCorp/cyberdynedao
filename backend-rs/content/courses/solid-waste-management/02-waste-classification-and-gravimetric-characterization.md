# Waste classification and gravimetric characterization

Before you can manage waste you must know **what it is** and **how much of
each kind** there is. Two complementary ideas do this: **classification**
(what hazard class and origin a waste belongs to) and **gravimetric
characterization** (the measured composition by weight).

**Classification** in Brazil follows **ABNT NBR 10004**, which sorts solid
waste by the risk it poses:

- **Class I - hazardous** - flammable, corrosive, reactive, toxic or
  pathogenic (solvents, batteries, some healthcare waste).
- **Class II A - non-inert** - can biodegrade, burn or dissolve in water
  (most organic and mixed municipal waste).
- **Class II B - inert** - does not leach significant contaminants (clean
  construction rubble, some glass).

Waste is also grouped by **origin**: municipal solid waste (MSW),
construction and demolition, industrial, healthcare, and special streams.

**Gravimetric characterization** samples the actual waste and sorts it into
categories - organics, paper, plastic, glass, metal, rejects - then weighs
each. A typical Brazilian MSW profile is dominated by the **organic
fraction** (about half by weight), which is why composting matters so much.

```text
Gravimetric composition (worked example, 200 kg sample)
  Organic (food, yard):   102 kg  ->  51 percent
  Paper and cardboard:     26 kg  ->  13 percent
  Plastic:                 34 kg  ->  17 percent
  Glass:                   06 kg  ->   3 percent
  Metal:                   06 kg  ->   3 percent
  Rejects and other:       26 kg  ->  13 percent
  Total:                  200 kg  -> 100 percent

Percent of a fraction = (mass of fraction / total mass) x 100
Organic: (102 / 200) x 100 = 51 percent
```

Two more numbers drive every downstream design decision:

- **Per-capita generation** - kg per person per day (often 0.8 to 1.2 in
  Brazilian cities). Total daily mass = per-capita x population.
- **Apparent density** - loose MSW is roughly 200 to 250 kg per cubic
  metre; this sets truck and landfill volumes.

```mermaid
graph TD
    SAMPLE["Representative waste sample"] --> SORT["Sort into categories"]
    SORT --> WEIGH["Weigh each category"]
    WEIGH --> PERCENT["Percent by mass"]
    PERCENT --> DESIGN["Feeds design decisions"]
    CLASS["NBR 10004 class"] --> DESIGN
```

Remember: classification tells you the **hazard and handling**;
characterization tells you the **quantities**. Together they turn "garbage"
into numbers you can engineer around.

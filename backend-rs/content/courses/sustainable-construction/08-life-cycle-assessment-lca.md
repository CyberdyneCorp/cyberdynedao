# Life-cycle assessment (LCA)

**Life-cycle assessment (LCA)** quantifies the environmental impact of an
asset across its **whole life**, so decisions are not made by shifting a
burden from one stage to another. It is standardized by **ISO 14040 and
14044**, and for buildings by **EN 15978** (with product-level rules in
EN 15804).

An LCA has **four phases** (ISO 14040):

1. **Goal and scope** - what is assessed, the boundary, and the
   **functional unit** (e.g. "one square metre of wall over 60 years").
2. **Inventory analysis (LCI)** - tally all inputs and outputs: energy,
   materials, emissions.
3. **Impact assessment (LCIA)** - translate the inventory into impacts, the
   headline usually being **Global Warming Potential** in kg CO2e.
4. **Interpretation** - find hotspots, test assumptions, draw conclusions.

**EN 15978** divides a building's life into **modules A to D**:

```text
A1-A3  Product      raw material supply, transport, manufacture
A4-A5  Construction transport to site, installation
B1-B7  Use          use, maintenance, repair, replacement, operational
                    energy (B6) and water (B7)
C1-C4  End of life   deconstruction, transport, waste processing, disposal
D      Beyond        reuse, recovery, recycling benefits and loads
```

A **cradle-to-gate** study covers A1-A3 only; **cradle-to-grave** covers A
to C; adding **Module D** gives the full circular picture. Choosing the
boundary honestly is essential - a small A1-A3 number can hide a large
maintenance (B) or disposal (C) burden.

```mermaid
graph LR
    GOAL["Goal and scope"] --> LCI["Inventory analysis"]
    LCI --> LCIA["Impact assessment"]
    LCIA --> INTERP["Interpretation"]
    A["A product and construction"] --> WHOLE["Whole life GWP"]
    B["B use stage"] --> WHOLE
    C["C end of life"] --> WHOLE
    D["D beyond boundary"] --> WHOLE
```

A worked **whole-life carbon** roll-up for one square metre of an external
wall over a 60 year study period, per functional unit:

```text
Functional unit: 1 m2 of wall, 60 year reference study period

  A1-A3  Product manufacture        =  120 kg CO2e
  A4-A5  Transport and install      =   15 kg CO2e
  B4     Replace cladding once      =   40 kg CO2e
  C1-C4  End of life                =   10 kg CO2e
  ------------------------------------------------
  Whole-life embodied (A to C)      =  185 kg CO2e / m2

  D      Recycling credit           =  -25 kg CO2e  (reported separately)

Net with Module D                   =  160 kg CO2e / m2
```

Remember: LCA stops you from "winning" one stage while losing overall -
pick a functional unit, set an honest boundary, and add up the whole life.

# The energy transition and the chemical industry

The chemical industry is uniquely hard to decarbonize because it needs
carbon **twice**: as an **energy** source (high-temperature process heat,
often above 500 C for steam cracking and reforming) and as a **feedstock**
(the carbon atoms in plastics, fertilizers, and solvents come from oil, gas,
or coal). You cannot electrify away the atoms in the product.

Emissions come in three **scopes** (GHG Protocol):

- **Scope 1** - direct, from combustion and reactions on site.
- **Scope 2** - indirect, from purchased electricity and steam.
- **Scope 3** - up and down the value chain (feedstock production, product
  end-of-life).

The **abatement levers** map onto the rest of this course:

- **Electrify the heat** - replace fired heaters with electric ones (Lesson 4).
- **Switch the hydrogen** - grey to green H2 (Lesson 2).
- **Capture what remains** - CCUS on concentrated stacks (Lesson 3).
- **Do more with less** - process intensification (Lesson 5).
- **Change the carbon source** - biomass and recycled carbon (Lessons 6-7).

A first quantitative screen is **marginal abatement cost (MAC)** - the cost
to avoid one tonne of CO2. You rank levers cheapest first:

```text
Marginal abatement cost:
  MAC = (annualized cost of option - annualized cost of baseline)
        / (baseline emissions - option emissions)     [USD per tonne CO2]

Worked screen (per year, one furnace):
  Baseline (gas-fired): cost 1.0 M USD, emits 20,000 t CO2
  Electric option:      cost 1.6 M USD, emits  4,000 t CO2 (clean grid)

  MAC = (1.6 - 1.0) M USD / (20,000 - 4,000) t
      = 600,000 USD / 16,000 t
      = 37.5 USD per tonne CO2 avoided

  If the carbon price > 37.5 USD/t, the switch pays for itself.
```

```mermaid
graph TD
    CHEM["Chemical plant emissions"] --> S1["Scope 1 combustion and reactions"]
    CHEM --> S2["Scope 2 purchased power and steam"]
    CHEM --> S3["Scope 3 feedstock and end of life"]
    S1 --> LEVER["Abatement levers"]
    S2 --> LEVER
    S3 --> LEVER
    LEVER --> RANK["Rank by marginal abatement cost"]
```

Remember: the industry needs carbon as both fuel and feedstock, so
decarbonization is a **portfolio** ranked by cost per tonne avoided - not one
silver bullet.

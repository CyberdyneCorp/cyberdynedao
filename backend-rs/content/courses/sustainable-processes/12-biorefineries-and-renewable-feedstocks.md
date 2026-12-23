# Biorefineries and renewable feedstocks

A **biorefinery** is to biomass what an oil refinery is to crude: it takes a
renewable carbon source - crops, wood, agricultural residues, algae, waste -
and fractionates it into fuels, chemicals, and materials. The point is to
change the **feedstock carbon** from fossil to biogenic, addressing the atoms
in the product, not just the process energy.

Feedstock generations:

- **First generation** - sugars, starch, vegetable oils (competes with food).
- **Second generation** - **lignocellulosic** residues (straw, bagasse, wood):
  cellulose, hemicellulose, and lignin. No food competition, but the
  recalcitrant structure is harder to break down.
- **Third generation** - algae and waste streams.

Conversion platforms:

- **Biochemical** - **pretreatment** to open the structure, **enzymatic
  hydrolysis** to sugars, then **fermentation** to ethanol, lactic acid, or
  building blocks. The route to bio-based **succinic acid** and PLA plastics.
- **Thermochemical** - **gasification** to syngas (CO + H2) for catalytic
  synthesis, or **pyrolysis** to bio-oil.

A biorefinery is only sustainable if it is **carbon-efficient**. The key
screen is **atom economy** and carbon yield:

```text
Atom economy (Trost):
    AE = (mass of atoms in desired product / mass of all reactant atoms) * 100%

Fermentation of glucose to ethanol:
    C6H12O6 -> 2 C2H5OH + 2 CO2
    glucose MW = 180.16
    2 ethanol = 2 * 46.07 = 92.14
    AE = 92.14 / 180.16 * 100 = 51.1%
    => ~49% of the carbon mass leaves as CO2 - a hard ceiling for this route
```

That CO2 is biogenic (recently from the air), and it is a **concentrated,
capturable** stream - so fermentation plus CCUS can be net carbon-negative.

```mermaid
graph LR
    BIO["Biomass feedstock"] --> PRE["Pretreatment"]
    PRE --> SUGAR["Sugars from hydrolysis"]
    SUGAR --> FERM["Fermentation"]
    FERM --> PROD["Bio fuels and chemicals"]
    FERM --> CO2["Biogenic CO2 capturable"]
    BIO --> GAS["Gasification to syngas"]
    GAS --> SYN["Catalytic synthesis"]
```

Remember: biorefineries swap **fossil carbon for biogenic carbon**;
lignocellulosic and waste feedstocks avoid the food-versus-fuel trap, and the
carbon yield (atom economy) decides whether a given route is worth building.

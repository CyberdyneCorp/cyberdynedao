# Green chemistry and cleaner production

The cheapest pollutant to control is the one you design out. **Green
chemistry** rethinks the reaction itself, and **cleaner production** does
the same for the whole process, so waste and hazard are prevented at the
source rather than treated later. Anastas and Warner's **twelve principles
of green chemistry** put prevention first: safer solvents, catalysis over
stoichiometric reagents, renewable feedstocks, and designing products to
degrade.

Two quantitative yardsticks tell you how wasteful a synthesis is:

- **Atom economy** - of all the atoms in the reactants, what fraction ends
  up in the desired product. High atom economy means less inherent waste.
- **E-factor** - kilograms of waste produced per kilogram of product.
  Bulk chemicals sit near 1-5; pharmaceuticals can exceed 100.

```text
Atom economy = (mass of desired product atoms / total mass of reactant atoms) * 100

Example - a reaction with product molar mass 180 g/mol from reactants
totaling 250 g/mol of atoms:
atom economy = 180 / 250 * 100 = 72 percent
(28 percent of the reactant mass is destined to become byproduct)

E-factor = total waste mass / product mass
Produce 100 kg product, generate 3500 kg waste (solvents, salts, water):
E-factor = 3500 / 100 = 35 kg waste per kg product

Switching to a catalytic route that cuts solvent waste to 800 kg:
E-factor = 800 / 100 = 8  ->  a large reduction in waste at the source
```

```mermaid
graph LR
    FEED["Feedstock choice"] --> RXN["Reaction design"]
    RXN --> CAT["Catalysis not stoichiometric"]
    CAT --> SOLV["Safer or no solvent"]
    SOLV --> AE["High atom economy"]
    AE --> EF["Low E-factor"]
    EF --> LESS["Less waste to treat"]
```

Remember: measure a synthesis by atom economy and E-factor, then redesign -
catalysis, safer solvents, better feedstocks - so the waste is never made.
Prevention beats treatment on both cost and risk.

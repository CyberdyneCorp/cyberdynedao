# Electrification and electrochemical processes

Much of a chemical plant's Scope 1 emissions come from **burning fuel to make
heat**. If the grid is clean, replacing that combustion with **electricity**
removes those emissions directly. Two families:

**Electrified heat** - do the same job with electrons:

- **Electric resistance and induction** heaters for furnaces.
- **Industrial heat pumps** - the standout for low-to-medium temperatures.
  A heat pump moves heat rather than making it, so its **coefficient of
  performance (COP)** is well above 1.

```text
Heat pump performance:
    COP = useful heat delivered / electrical work in
    Carnot ceiling: COP_max = T_hot / (T_hot - T_cold)   [kelvin]

Worked example (waste heat 40 C -> process 90 C):
    T_hot = 363 K, T_cold = 313 K
    COP_max = 363 / (363 - 313) = 7.3
    Real COP ~ 0.5 * Carnot ~ 3.6
    => 1 kWh electricity delivers ~3.6 kWh of process heat
```

**Electrochemistry** - drive the *reaction* with electrons instead of a
thermal/catalytic route. The electron becomes the reagent: chlor-alkali
(chlorine and caustic soda) is the classic large-scale example, and emerging
routes do **CO2 electroreduction** to CO or formate and **electrochemical
ammonia**. Selectivity is measured by **Faradaic efficiency** - the fraction
of charge that made the product you wanted rather than a side reaction like
hydrogen evolution.

```python
# Faradaic efficiency for CO2 -> CO
F = 96485
n = 2                 # electrons per CO
charge = 96485 * 3    # C passed (3 mol electrons)
mol_CO_made = 1.2     # measured product
ideal_mol = charge / (n * F)     # 1.5 mol if 100% selective
faradaic_eff = mol_CO_made / ideal_mol
print(round(faradaic_eff, 2))    # 0.80 -> 80% of charge made CO
```

```mermaid
graph TD
    POWER["Clean electricity"] --> HEAT["Electrified heat"]
    POWER --> ECHEM["Electrochemical reactor"]
    HEAT --> HP["Heat pump high COP"]
    HEAT --> RES["Resistance or induction"]
    ECHEM --> PROD["Product from electrons"]
    ECHEM --> FE["Faradaic efficiency selectivity"]
```

Remember: electrify **heat** where a heat pump's COP multiplies each kWh, and
use **electrochemistry** to make electrons the reagent - both only cut
emissions if the electricity is clean.

# Capital cost estimation (CAPEX)

**Capital expenditure (CAPEX)** is the one-time cost to design, build and
commission a plant before it earns a cent. It is dominated by equipment,
but the equipment is only a fraction of the total: pipes, instruments,
electrical, civil works, engineering and contingency multiply it up.

Estimates come in **classes** of increasing accuracy and effort. The AACE
International system runs from **Class 5** (order-of-magnitude, plus or
minus 30 to 50 percent) to **Class 1** (definitive, plus or minus 5 to 10
percent). You do not pay for a Class 1 estimate to screen an idea.

Two workhorse methods:

- **Capacity scaling (the six-tenths rule)** - scale a known plant cost by
  the capacity ratio raised to an exponent (about 0.6). Bigger plants cost
  less per unit of capacity - economy of scale.
- **Factored (Lang / Hand) estimates** - price the major equipment, then
  multiply by installation factors to reach total installed cost, and by a
  **Lang factor** to reach total capital. Aspen Process Economic Analyzer
  automates this from a simulation.

The six-tenths rule, worked:

```text
Cost scaling (six-tenths rule):
  Cost_2 = Cost_1 * (Capacity_2 / Capacity_1) ^ n,  n approx 0.6

Known:  a 100,000 t/yr plant cost 40 MUSD.
Want:   cost of a 250,000 t/yr plant of the same type.

  Cost_2 = 40 * (250,000 / 100,000) ^ 0.6
         = 40 * (2.5) ^ 0.6
         = 40 * 1.732
         = 69.3 MUSD

Per-unit capacity: 400 USD/t vs 277 USD/t -> economy of scale.
Then adjust to today with a cost index (e.g. CEPCI):
  Cost_now = Cost_then * (Index_now / Index_then)
```

```mermaid
graph TD
    EQ["Purchased equipment cost"] --> INST["Installation factors"]
    INST --> TIC["Total installed cost"]
    TIC --> IND["Indirect costs engineering"]
    IND --> CONT["Contingency"]
    CONT --> TCI["Total capital investment"]
    TCI --> CLASS["AACE estimate class sets accuracy"]
```

Remember: equipment is the seed, factors grow it to total capital, and the
estimate class tells you how much to trust the number.

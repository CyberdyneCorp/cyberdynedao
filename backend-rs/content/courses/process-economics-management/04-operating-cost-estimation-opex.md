# Operating cost estimation (OPEX)

**Operating expenditure (OPEX)** is the recurring annual cost to run the
plant. Where CAPEX is one-time, OPEX repeats every year the plant operates,
and over a plant life it usually dwarfs the capital cost.

Split OPEX into two families:

- **Variable costs** scale with production rate: **raw materials**
  (usually the largest single item in a chemical process), **utilities**
  (steam, cooling water, electricity, refrigeration), and consumables like
  catalyst and solvents.
- **Fixed costs** are incurred whether you make one tonne or full rate:
  **operating labour** and supervision, **maintenance** (often estimated
  as a percentage of CAPEX, say 3 to 5 percent per year), insurance, local
  taxes and plant overhead.

Raw-material cost per tonne of product comes straight from the **mass
balance** and yield - poor yield burns money twice, in wasted feed and in
extra separation. Utility cost comes from the **energy balance** and unit
utility prices.

A simple annual OPEX build-up:

```text
Annual operating cost (per year), 200,000 t/yr product:

  Raw materials: 1.1 t feed / t product at 600 USD/t feed
     = 200,000 * 1.1 * 600            = 132.0 MUSD/yr
  Utilities: 4 GJ steam / t at 8 USD/GJ
     = 200,000 * 4 * 8                =   6.4 MUSD/yr
  Fixed - labour, 20 operators at 90 kUSD =  1.8 MUSD/yr
  Fixed - maintenance, 4 percent of 70 MUSD CAPEX =  2.8 MUSD/yr
  Overhead and insurance                =   1.5 MUSD/yr
  ------------------------------------------------------
  Total annual OPEX                     = 144.5 MUSD/yr

  Cash cost of production = 144.5 / 200,000 = 722 USD/t
```

```mermaid
graph TD
    OPEX["Annual operating cost"] --> VAR["Variable costs"]
    OPEX --> FIX["Fixed costs"]
    VAR --> RAW["Raw materials from mass balance"]
    VAR --> UTIL["Utilities from energy balance"]
    FIX --> LAB["Labour and supervision"]
    FIX --> MAINT["Maintenance percent of CAPEX"]
```

Remember: raw materials usually dominate, variable costs follow the mass
and energy balances, and fixed costs run whether the plant is busy or idle.

# Techno-economic and life-cycle analysis of new processes

Every technology in this course competes for capital, and "green" is not
enough - a new process must be **economically viable** and deliver a **real**
environmental benefit across its whole life. Two complementary analyses
decide:

- **Techno-economic analysis (TEA)** - is it profitable? Combines capital
  cost (CAPEX), operating cost (OPEX), and revenue over the project life.
- **Life-cycle assessment (LCA)** - is it actually greener? Counts
  environmental impacts from raw material to disposal (**cradle to grave**),
  per ISO 14040/14044, to avoid **burden-shifting** (fixing CO2 while
  worsening water or land use).

The headline TEA metric for an energy product is the **levelized cost** - the
break-even price over the plant's life:

```python
# Levelized cost of hydrogen (LCOH)
capex = 800e6          # USD
opex_yr = 40e6         # USD/year (incl. electricity)
h2_yr = 60000e3        # kg/year
life = 20              # years
rate = 0.08            # discount rate

# capital recovery factor annualizes CAPEX
crf = rate * (1 + rate)**life / ((1 + rate)**life - 1)   # ~0.1019
annual_cost = capex * crf + opex_yr
LCOH = annual_cost / h2_yr
print(round(LCOH, 2))    # ~1.36 USD/kg  (excl. detail; illustrative)
```

For LCA, the analogous metric is the **carbon footprint per unit of product**
(kg CO2-equivalent per kg), summed over every life stage. A green H2 plant on
a *coal* grid can have a worse footprint than grey H2 - LCA catches that;
looking only at the plant gate would miss it.

Modern practice does both digitally: an **Aspen / HYSYS / DWSIM** flowsheet
supplies the mass and energy balances, feeding a TEA spreadsheet and an LCA
model, and increasingly a **digital twin** plus **machine-learning
surrogate** explores thousands of design and operating cases (a Bayesian or
genetic optimizer minimizing cost and CO2 together on a **Pareto frontier**).

```mermaid
graph TD
    FLOW["Flowsheet model Aspen or DWSIM"] --> MB["Mass and energy balance"]
    MB --> TEA["Techno economic analysis"]
    MB --> LCA["Life cycle assessment"]
    TEA --> LCOX["Levelized cost per unit"]
    LCA --> CO2["CO2 equivalent per unit"]
    LCOX --> OPT["ML optimizer Pareto frontier"]
    CO2 --> OPT
```

Remember: **TEA asks 'does it pay?' and LCA asks 'is it truly greener?'** - a
new process must pass both, evaluated cradle-to-grave, and digital
flowsheets, twins, and ML optimizers are how that trade-off is explored today.

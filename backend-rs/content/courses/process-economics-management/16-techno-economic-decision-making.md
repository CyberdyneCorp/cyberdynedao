# Techno-economic decision-making

The final skill is putting it all together: a **techno-economic
assessment (TEA)** links the *technical* design to the *economic* outcome
so a decision-maker can choose. It is the bridge from a process simulation
to a sanctioned project.

The chain of a TEA:

1. **Process model** - simulate the flowsheet (Aspen Plus, HYSYS, DWSIM)
   to get the mass and energy balances and equipment sizes.
2. **CAPEX** - size and cost the equipment, factor up to total capital.
3. **OPEX** - feed raw-material and utility rates from the balances into
   annual operating cost.
4. **Cash-flow model** - build the year-by-year after-tax cash flow over
   the plant life, including depreciation and working capital.
5. **Metrics** - discount to NPV, solve for IRR, compute payback.
6. **Uncertainty** - sensitivity and Monte Carlo on the key drivers.

A common single-number output is the **minimum selling price** or **levelised
cost** - the product price at which **NPV equals zero** at the hurdle rate.
It answers "what must we sell at to just clear our required return?" and
lets you compare competing technologies on one axis.

Minimum selling price, worked:

```text
Levelised / minimum selling price: solve for price where NPV = 0.

  Annualise CAPEX with the capital recovery factor CRF:
     CRF = i(1+i)^n / ((1+i)^n - 1),  i=0.10, n=15
     CRF = 0.10*1.1^15 / (1.1^15 - 1) = 0.1315
  Annualised capital = 70 MUSD * 0.1315        = 9.20 MUSD/yr
  Annual OPEX                                   = 40.0 MUSD/yr
  Total annual cost                             = 49.2 MUSD/yr
  Annual production                             = 100,000 t/yr

  Minimum selling price = 49.2e6 / 100,000 = 492 USD/t

If the market price exceeds ~492 USD/t, the project clears its hurdle.
```

```mermaid
graph LR
    SIM["Process simulation"] --> CAPEX3["CAPEX estimate"]
    SIM --> OPEX3["OPEX estimate"]
    CAPEX3 --> CF["Cash flow model"]
    OPEX3 --> CF
    CF --> MET["NPV IRR payback"]
    MET --> RISK["Sensitivity and Monte Carlo"]
    RISK --> DEC{"Clears hurdle rate"}
    DEC -->|"yes"| SANC["Sanction and deliver"]
    DEC -->|"no"| REW["Rework or reject"]
```

Remember: a techno-economic assessment turns a flowsheet into a decision -
model the process, cost it, build the cash flow, judge it on NPV and a
minimum selling price, and stress the drivers before you sanction.

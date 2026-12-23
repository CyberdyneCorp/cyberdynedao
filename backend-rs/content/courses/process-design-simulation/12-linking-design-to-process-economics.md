# Linking design to process economics

A design is only good if it makes money. Every simulation decision - a
larger column for higher purity, a tighter delta-T-min for less steam, a
recycle to raise conversion - is a trade between **capital cost (CAPEX)**
and **operating cost (OPEX)**. Economics is how the design is judged.

The building blocks:

- **CAPEX** - the one-time cost to build. Equipment cost usually scales
  with size by the **six-tenths rule**: doubling capacity does *not*
  double cost. Bare equipment is multiplied up by **Lang factors** to
  cover installation, piping, instruments and engineering, giving the
  total plant investment.
- **OPEX** - the recurring cost to run: raw materials (often dominant),
  utilities (steam, cooling water, electricity), labour and maintenance.
- **Profitability** - combine them over the plant life with the time value
  of money: **Net Present Value (NPV)**, **payback period**, and
  **discounted cash flow rate of return**.

The six-tenths (economy-of-scale) scaling rule:

```text
Cost_2 = Cost_1 * (Size_2 / Size_1) ^ 0.6

Example: a reactor for 100 m3/h costs 500,000 USD.
Estimate the cost at 200 m3/h:
  Cost_2 = 500,000 * (200/100)^0.6
         = 500,000 * 2^0.6
         = 500,000 * 1.516
         = 758,000 USD
Doubling the size raised cost by ~52 percent, not 100 percent - which is
why bigger single units are usually cheaper per unit of capacity.
```

A quick calculation in Python of a simple payback and NPV:

```python
capex = 758_000            # installed equipment cost, USD
annual_profit = 220_000    # revenue minus OPEX, USD/year
rate = 0.10                # discount rate
life = 8                   # years

payback = capex / annual_profit                    # simple payback
npv = -capex + sum(annual_profit / (1 + rate) ** t
                   for t in range(1, life + 1))     # discounted
print(f"payback = {payback:.1f} yr")   # -> 3.4 yr
print(f"NPV = {npv:,.0f} USD")         # -> 415,000 USD (positive = worth it)
```

Modern simulators plug straight into this: **Aspen Process Economic
Analyzer** and HYSYS economics map each block to sized, costed equipment,
so you can see a design change ripple into CAPEX, OPEX and NPV immediately.

```mermaid
graph LR
    DESIGN["Simulation and sizing"] --> CAPEX["Capital cost CAPEX"]
    DESIGN --> OPEX["Operating cost OPEX"]
    CAPEX --> CASH["Cash flow over plant life"]
    OPEX --> CASH
    CASH --> NPV["NPV and payback"]
    NPV --> DECIDE["Accept or revise design"]
    DECIDE -->|"revise"| DESIGN
```

Remember: design choices are CAPEX-versus-OPEX trades; equipment scales by
the six-tenths rule, and NPV or payback - not size alone - decides whether
a flowsheet is worth building.

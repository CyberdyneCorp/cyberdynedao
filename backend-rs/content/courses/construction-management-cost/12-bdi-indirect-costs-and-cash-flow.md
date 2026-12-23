# BDI, indirect costs and cash flow

The direct cost is not the price. To turn direct cost into a **selling
price**, you add **indirect costs**, taxes and profit through the **BDI**
(*Beneficios e Despesas Indiretas* - a benchmark discussed in Brazil by
TCU Acordao 2622/2013 and NBR conventions). Everything that is not a
direct input to a specific service lives here:

- **Site indirect costs (canteiro)** - site management salaries,
  temporary facilities, security, insurance: real costs not tied to one
  service, often carried as a separate item or inside BDI.
- **Central administration** - the head-office overhead a project must
  help pay for.
- **Financial cost** - the cost of financing the works before payment.
- **Risk / contingency** - allowance for uncertain events.
- **Taxes on turnover** - e.g. ISS, PIS, COFINS.
- **Profit** - the contractor's margin.

BDI is expressed as a **markup rate** applied to the direct cost:

```text
BDI rate (multiplicative form):

BDI = ( (1 + AC + R + F) * (1 + G) ) / (1 - T) - 1

  AC = admin + site indirects   (e.g. 0.08)
  R  = risk / contingency       (e.g. 0.01)
  F  = financial cost           (e.g. 0.01)
  G  = profit                   (e.g. 0.07)
  T  = taxes on turnover        (e.g. 0.0865)

  BDI = ((1 + 0.08 + 0.01 + 0.01) * (1 + 0.07)) / (1 - 0.0865) - 1
      = (1.10 * 1.07) / 0.9135 - 1
      = 1.1770 / 0.9135 - 1  =  0.2885  ->  28.85 percent

Selling price = direct cost * (1 + BDI)
  = 339 760.00 * 1.2885 = 437 785.00 (approx)
```

Money also has **timing**. The **cash flow** spreads cost and revenue
across the schedule; because expenses often lead receipts, a project
usually needs **working capital**. Plotting cumulative cost over time
gives the classic **S-curve** (slow start, steep middle, tapering end),
the baseline you later compare actual spend against.

```text
Cumulative cost S-curve (planned, R$ thousand)

Month    1    2    3    4    5    6
Monthly  20   55   90   95   60   30
Cumul.   20   75  165  260  320  350   <- slow, steep, taper
```

```mermaid
graph LR
    DC["Direct cost"] --> ADD["Add indirects admin risk finance"]
    ADD --> TAX["Apply taxes and profit"]
    TAX --> BDI["BDI markup rate"]
    BDI --> PRICE["Selling price"]
    PRICE --> SCURVE["Distribute over time S-curve"]
    SCURVE --> CAP["Working capital need"]
```

Remember: **price = direct cost * (1 + BDI)**, BDI packages indirects,
taxes, risk and profit, and the S-curve turns that price into a
time-phased plan you will control against.

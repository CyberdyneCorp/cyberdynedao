# 4D/5D BIM planning and earned-value control

Modern planning is **digital**. A **BIM** (Building Information Modeling)
model is a coordinated 3D database of the asset. Linking that model to
**time** gives **4D**; linking it further to **cost** gives **5D**:

- **4D BIM** - each model element is tied to a schedule activity, so you
  can **simulate the build sequence** visually, spot space and access
  clashes, and communicate the plan far better than a bar chart.
- **5D BIM** - quantities extracted from the model drive the cost, so a
  design change updates quantities, cost and schedule together. Open
  exchange uses **IFC** (the neutral **openBIM** format).

Digital planning still needs **objective control**. **Earned Value
Management (EVM)** measures progress in money, combining scope, schedule
and cost in three base values:

- **PV** (Planned Value) - budgeted cost of work **scheduled** to date.
- **EV** (Earned Value) - budgeted cost of work **actually done** to date.
- **AC** (Actual Cost) - what that done work actually cost.

From these come the variances and indices:

```text
Earned Value control - end of month 4

Planned value  PV = 260 000   (from the S-curve)
Earned value   EV = 234 000   (percent complete * budget)
Actual cost    AC = 250 000   (invoices and payroll)

Schedule variance  SV = EV - PV = 234 000 - 260 000 = -26 000  (behind)
Cost variance      CV = EV - AC = 234 000 - 250 000 = -16 000  (over)

Schedule Perf. Index  SPI = EV / PV = 234000 / 260000 = 0.90
Cost Perf. Index      CPI = EV / AC = 234000 / 250000 = 0.94

Estimate at Completion (typical):
  EAC = BAC / CPI = 500 000 / 0.94 = 531 915  (forecast overrun)
```

SPI and CPI below 1.0 both signal trouble - here the project is **behind
schedule and over cost**, and the forecast EAC exceeds the budget at
completion (BAC). EVM turns a vague "we feel late" into a number and a
forecast.

```mermaid
graph TD
    MODEL["3D BIM model"] --> D4["Link to schedule 4D"]
    MODEL --> D5["Link to cost 5D"]
    D4 --> PLAN["Time phased plan PV"]
    D5 --> BUDGET["Model based budget"]
    PLAN --> EVM["Earned value EV AC"]
    EVM --> INDEX["SPI and CPI and EAC forecast"]
```

Remember: 4D/5D BIM builds the project virtually before it is built for
real, and earned value control measures schedule and cost performance in
one consistent currency - SPI and CPI under 1.0 mean act now.

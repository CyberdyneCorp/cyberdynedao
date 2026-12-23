# Profitability metrics (NPV, IRR, payback)

With discounted cash flows in hand, three metrics turn the stream into a
go / no-go answer. Each asks a different question.

**Net Present Value (NPV)** - the sum of every cash flow discounted to
today. **NPV greater than zero** means the project earns more than the
discount rate demands; it creates value. NPV is the single most defensible
metric because it is in money and it respects the time value of money.

```text
NPV = sum over n of  CF_n / (1 + i)^n

From the year 0-5 table (i = 10 percent): NPV = -1.77 MUSD  (reject)
```

**Internal Rate of Return (IRR)** - the discount rate that makes NPV
exactly zero. Compare it to the **hurdle rate**: if IRR is above the
hurdle, accept. IRR is intuitive (a percentage) but has traps: it assumes
reinvestment at the IRR, and unconventional cash flows (sign changes) can
give multiple IRRs.

**Payback period** - how long until cumulative cash flow turns positive.
**Simple payback** ignores the time value of money; **discounted payback**
uses discounted flows. Payback measures how fast you get your money back
(a rough risk/liquidity gauge) but ignores everything after break-even, so
never use it alone.

```text
Simple payback (undiscounted), CAPEX 70 MUSD, 18 MUSD/yr net:
  Payback = 70 / 18 = 3.9 years

Rule set:
  NPV > 0          -> accept (creates value at the discount rate)
  IRR > hurdle     -> accept
  Payback          -> supporting risk gauge only, not decisive
```

```mermaid
graph TD
    CF["Discounted cash flows"] --> NPV["NPV sum of discounted flows"]
    CF --> IRR["IRR rate where NPV is zero"]
    CF --> PB["Payback time to break even"]
    NPV --> DEC{"NPV greater than zero"}
    DEC -->|"yes"| GO["Create value accept"]
    DEC -->|"no"| STOP["Reject or rework"]
    IRR --> HURD["Compare to hurdle rate"]
```

Remember: NPV decides (value in money), IRR communicates (a percentage to
compare with the hurdle), and payback flags risk - use NPV as the anchor.

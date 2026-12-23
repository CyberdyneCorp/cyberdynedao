# Sustainability principles in civil works

**Sustainable construction** means meeting present needs without
compromising the ability of future generations to meet theirs. In practice
it balances **three pillars** - often called the triple bottom line:

- **Environmental** - minimize carbon, resource use, pollution, and habitat
  loss across the whole life of the asset.
- **Social** - safety, health, comfort, accessibility, and fair labor for
  the people who build and use the works.
- **Economic** - deliver value across the life cycle, not just the lowest
  bid on day one. Cheap to build can be expensive to run.

A recurring trap is **first cost tunnel vision**. A sustainable design is
judged on **life-cycle cost** and **life-cycle carbon**, where a higher
capital cost is often repaid many times over in operation.

The discipline is to apply the **reduction hierarchy** in order - avoid
demand first, then be efficient, then supply what remains cleanly, and only
then offset. This ordering matters: an unbuilt lane or an avoided tonne of
concrete is always cheaper and cleaner than a green version of it.

```mermaid
graph TD
    NEED["Project need"] --> AVOID["Avoid demand first"]
    AVOID --> EFF["Improve efficiency"]
    EFF --> CLEAN["Supply cleanly"]
    CLEAN --> OFFSET["Offset residual only"]
    ENV["Environmental"] --> TBL["Triple bottom line"]
    SOC["Social"] --> TBL
    ECON["Economic"] --> TBL
```

A simple **life-cycle cost** comparison shows why first cost misleads. Two
pump options for a water utility, over a 25 year life at a 6 percent
discount rate:

```text
Life-cycle cost = Capital + Present value of running costs

Option A (standard pump)
  Capital            = 100,000
  Annual energy      =  30,000 / yr
  PV factor (6%,25y) =  12.78
  PV of energy       =  30,000 x 12.78 = 383,400
  Life-cycle cost    = 100,000 + 383,400 = 483,400

Option B (efficient pump)
  Capital            = 140,000
  Annual energy      =  20,000 / yr
  PV of energy       =  20,000 x 12.78 = 255,600
  Life-cycle cost    = 140,000 + 255,600 = 395,600

Result: Option B costs 40,000 more up front but saves ~87,800 over life.
```

Remember: sustainability is not one green feature bolted on - it is
optimizing the whole system across its whole life against all three pillars.

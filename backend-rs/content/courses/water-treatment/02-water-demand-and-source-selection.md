# Water demand and source selection

Before you design any treatment, you must answer two questions: **how much
water is needed**, and **where does it come from**. Both drive every tank
size and pipe diameter downstream.

**Demand** is estimated from population and a **per-capita consumption**
figure (litres per person per day, often written L/cap/day or qpc). You
project the served population to a design horizon, multiply by consumption,
and apply peaking factors - because peak-day and peak-hour flows are much
larger than the average.

```text
Average daily demand:
  Q_avg = P * q / 86400        [L/s]
    P = population served [inhabitants]
    q = per-capita consumption [L/cap/day]
    86400 = seconds per day

Worked example (design horizon):
  P = 50,000 inhabitants
  q = 200 L/cap/day
  Q_avg = 50,000 * 200 / 86400 = 115.7 L/s

Peak factors (ABNT NBR 12211 style):
  K1 (max day)  = 1.2
  K2 (max hour) = 1.5
  Q_peak_hour = Q_avg * K1 * K2 = 115.7 * 1.2 * 1.5 = 208.3 L/s
```

**Source selection** trades off quantity, quality, and reliability:

- **Surface water** (rivers, lakes, reservoirs) - abundant but variable and
  exposed: turbidity spikes after rain, seasonal algae, pollution risk.
  Usually needs the full treatment train.
- **Groundwater** (wells, springs) - naturally filtered and steadier, often
  low turbidity, but can carry hardness, iron, manganese, nitrate, or
  arsenic. Frequently needs less clarification but targeted removal.
- **Reuse and desalination** - increasingly used where fresh sources are
  scarce; membrane-heavy and energy-intensive.

The **multiple-barrier principle** underlies it all: protect the source
first (a clean catchment is the cheapest treatment), then rely on
successive treatment barriers, so no single failure reaches the consumer.

```mermaid
graph TD
    POP["Projected population"] --> DEM["Estimate demand qpc times P"]
    DEM --> PEAK["Apply peak factors K1 and K2"]
    PEAK --> NEED["Design flow"]
    SRC["Candidate sources"] --> QUAL["Assess quantity and quality"]
    QUAL --> NEED
    NEED --> TRAIN["Size the treatment train"]
```

Remember: demand sets the *size* of the plant; source quality sets the
*shape* of the treatment train.

# Water reuse and rainwater harvesting

Buildings can cut potable demand by reusing water for **non-potable** uses
- toilet flushing, irrigation, washing, cooling. Two main sources:

- **Rainwater harvesting** - captured roof rain, screened and stored, used
  for flushing and irrigation. In Brazil, **NBR 15527** governs rainwater
  for non-potable uses.
- **Greywater reuse** - lightly used water from showers and basins (not
  toilet/kitchen 'blackwater'), treated and reused for flushing and
  irrigation.

A key design element is **first-flush diversion**: the first few
millimetres of rain wash dust and debris off the roof and are diverted
away before clean water reaches the storage tank. Reuse plumbing is a
**separate, clearly marked (purple) network** that must never cross-connect
to potable water.

```mermaid
graph TD
    RAIN["Roof rainfall"] --> FF["First flush diverter"]
    FF --> FILT["Screen and filter"]
    FILT --> TANK["Reuse storage tank"]
    GREY["Greywater from showers"] --> TREAT["Greywater treatment"]
    TREAT --> TANK
    TANK --> NONPOT["Toilets and irrigation"]
    TANK --> TOPUP["Potable top up if empty"]
```

**Worked example - harvested rainwater and payback in demand.**

```text
Catchment (roof) area A = 200 m2
Annual rainfall P = 1400 mm/year = 1.4 m/year
Runoff/collection efficiency e = 0.80 (losses, first flush, filter)

Harvestable volume V = A x P x e
V = 200 x 1.4 x 0.80 = 224 m3/year

Toilet flushing demand (40 apts, non-potable):
  120 people x 6 flushes/day x 6 L = 4320 L/day
  Annual = 4320 x 365 = 1.58 million L = 1577 m3/year

Rainwater covers 224 / 1577 = 14% of flushing demand; combined with
greywater it can cover a large share, sharply cutting potable use.
Storage tank sized for a dry-spell buffer (e.g. 20 days x daily use).
```

Remember: reuse water for **non-potable** duties only, keep it on a
**separate marked network** with a potable top-up, and divert the dirty
**first flush** before storage.

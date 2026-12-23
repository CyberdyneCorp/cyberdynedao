# Monitoring restoration success

Restoration is a multi-year trajectory, not an event, so you must
**monitor** to know whether the site is on track - and adjust if it is
not. Good monitoring compares measured **indicators** against
**quantitative targets** derived from the reference ecosystem, over time.

What to track (the SER five-star / ecosystem-attributes framework groups
these): **absence of threats**, **physical conditions** (soil, hydrology),
**species composition**, **structural diversity**, **ecosystem function**
(nutrient cycling, productivity), and **external exchanges** (connectivity,
gene flow).

Design principles for credible monitoring:

- **Set SMART targets tied to the reference** - for example "canopy cover
  >= 70 percent by year 5", "native species richness >= 60 percent of
  reference by year 10".
- **Use controls or reference sites** - measure a reference and, ideally,
  an untreated control so you can attribute change to your intervention
  (a BACI design: before-after, control-impact).
- **Monitor the right interval** - dense early (establishment years) then
  periodic; woody systems need a decade or more.
- **Close the loop with adaptive management** - if an indicator is off
  target, diagnose and intervene (replant gaps, control invasives, fix
  hydrology), then keep measuring.

A common quantitative check is **seedling survival**, which drives
replanting decisions:

```python
# Survival rate and replanting decision
def survival(planted, alive, threshold=0.80):
    rate = alive / planted
    replant = max(0, planted - alive) if rate < threshold else 0
    return round(rate, 2), replant

rate, replant = survival(planted=6000, alive=4200)
print(rate, replant)   # -> 0.7 1800  (70% < 80% target -> replant 1800)
```

A first-year survival of **70 percent** is below the 80 percent target, so
the plan triggers replanting of about **1800 seedlings** - a concrete
adaptive-management action, decided by data against a target.

```mermaid
graph TD
    TARGET["Targets from reference ecosystem"] --> MEAS["Measure indicators over time"]
    MEAS --> COMP["Compare to targets and reference"]
    COMP --> ONTRACK["On track continue monitoring"]
    COMP --> OFF["Off target"]
    OFF --> ACT["Adaptive action replant or control"]
    ACT --> MEAS
```

Remember: define quantitative targets from the reference, measure against
controls over years, and feed the results into adaptive management - the
restoration loop only closes when monitoring changes what you do.

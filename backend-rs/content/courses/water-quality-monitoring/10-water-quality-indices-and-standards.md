# Water quality indices and standards

A monitoring campaign produces dozens of parameters. A **Water Quality
Index (WQI)** collapses them into a single 0-100 score so a river can be
labelled from *very bad* to *excellent* and compared across sites and
time. The widely used **NSF WQI** aggregates nine parameters - DO, fecal
coliforms, pH, BOD5, temperature change, total phosphate, nitrate,
turbidity, and total solids - each converted to a sub-index **qi** by a
rating curve, then combined with weights **wi**:

```text
Weighted-sum NSF WQI:

WQI = sum( wi * qi )    with sum(wi) = 1

  qi = sub-index (0-100) from each parameter rating curve
  wi = weight of that parameter (DO and coliforms weigh most)

Simplified worked example (3 parameters):
  DO         qi = 90, wi = 0.30 -> 27.0
  coliforms  qi = 60, wi = 0.30 -> 18.0
  turbidity  qi = 70, wi = 0.40 -> 28.0
  WQI = 27.0 + 18.0 + 28.0 = 73  -> good
```

An index summarizes; **standards** set the legal line. Standards are
**use-based** - the water is protected for its intended use:

| Framework            | Scope                    | Example limit                 |
| -------------------- | ------------------------ | ----------------------------- |
| WHO Guidelines       | Drinking water (global)  | E. coli 0 per 100 mL          |
| US EPA               | Drinking and ambient US  | Nitrate 10 mg/L as N          |
| CONAMA 357/2005      | Brazil surface classes   | DO not below 5 mg/L class 2   |
| CONAMA 430/2011      | Brazil effluent limits   | BOD removal or concentration  |
| ABNT NBR standards   | Sampling and methods     | Preservation and procedures   |

CONAMA 357 sorts fresh water into **classes** (special, 1, 2, 3, 4) by
intended use; the stricter the use (e.g. water supply with simple
treatment), the tighter the limits. A result is judged against the class
assigned to that stretch of river.

```mermaid
graph TD
    PARAMS["Many parameters measured"] --> SUB["Convert each to sub index qi"]
    SUB --> WEIGHT["Apply weights wi"]
    WEIGHT --> WQI["Single WQI score"]
    WQI --> CLASS["Compare to standard classes"]
    CLASS --> USE["Judge fitness for intended use"]
```

Remember: an index gives one comparable score for communication; the
standard - WHO, EPA, or CONAMA class - sets the pass/fail line for the
water's intended use.

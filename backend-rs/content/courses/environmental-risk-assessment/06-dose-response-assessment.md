# Dose-response assessment

**Dose-response assessment** is the toxicity half of risk: it quantifies
how the probability or severity of an effect changes with dose. It turns
"this is toxic" into a number you can multiply against exposure.

A central distinction shapes the whole calculation:

- **Threshold (non-carcinogenic) effects** - the body tolerates low doses
  with no observable adverse effect; harm appears only above a threshold.
  The key experimental points are the **NOAEL** (No Observed Adverse
  Effect Level) and **LOAEL** (Lowest Observed Adverse Effect Level).
- **Non-threshold (carcinogenic) effects** - assumed to have *no* safe
  dose; any exposure carries some incremental probability. The dose-
  response is treated as linear at low dose through the origin.

For threshold effects, regulators derive a **Reference Dose (RfD)** (or
Acceptable Daily Intake) - a daily dose believed safe over a lifetime -
by dividing a point of departure by **uncertainty factors (UF)**:

```text
RfD = POD / (UF1 x UF2 x ...)

POD = NOAEL or a benchmark dose, in mg per kg per day
UFs (each typically 10): interspecies, intraspecies (sensitive humans),
     subchronic-to-chronic, LOAEL-to-NOAEL, database gaps

Example:
  NOAEL = 5 mg per kg per day (chronic rat study)
  UF    = 10 (animal to human) x 10 (human variability) = 100
  RfD   = 5 / 100 = 0.05 mg per kg per day
```

For non-threshold (cancer) effects, the toxicity value is the **Slope
Factor (SF)** - the risk per unit dose - taken from the linear low-dose
slope of the dose-response curve.

```mermaid
graph TD
    STUDY["Toxicity study data"] --> POD["Point of departure NOAEL or BMD"]
    POD --> TYPE{"Threshold effect"}
    TYPE -->|"yes"| RFD["Divide by UF to get RfD"]
    TYPE -->|"no"| SF["Fit linear low dose slope factor"]
    RFD --> NONCANCER["Non cancer toxicity value"]
    SF --> CANCER["Cancer toxicity value"]
```

The **benchmark dose (BMD)** approach increasingly replaces the raw
NOAEL: it fits a model to all the data and takes the dose for a defined
response level (say a 10 percent increase), using its lower confidence
bound (BMDL) as the point of departure - more statistically robust than
picking one tested dose.

Remember: dose-response produces the toxicity number - an RfD for
threshold effects, a slope factor for carcinogens - that the exposure
estimate is later compared against or multiplied by.

# Conceptual site models and risk

A **conceptual site model (CSM)** is the organizing story of a contaminated
site: it links **sources** of contamination, the **pathways** by which
contaminants travel, and the **receptors** (people, ecosystems) that could
be exposed. If any one of source, pathway or receptor is missing, there is
no complete exposure and therefore no risk by that route - this
**source-pathway-receptor** linkage is the heart of risk-based cleanup.

Typical elements:

- **Sources** - a leaking tank, a spill, a DNAPL pool, contaminated soil.
- **Pathways** - groundwater flow to a drinking well, vapor intrusion into a
  building, dermal contact, dust inhalation, uptake into crops.
- **Receptors** - residents, workers, aquatic life; each with different
  exposure and sensitivity.

**Human-health risk assessment** turns the CSM into numbers. Exposure is the
intake of a chemical; toxicity is how harmful a given intake is. The two are
combined differently for the two kinds of health effect:

```text
Chronic daily intake (drinking water, simplified):
    CDI = (C * IR * EF * ED) / (BW * AT)
    C=conc, IR=intake rate, EF=exposure freq, ED=duration,
    BW=body weight, AT=averaging time

Non-carcinogens - Hazard Quotient:
    HQ = CDI / RfD          (RfD = reference dose)
    HQ <= 1  ->  acceptable;  HQ > 1  ->  concern

Carcinogens - Excess Lifetime Cancer Risk:
    Risk = CDI * SF         (SF = slope factor)
    Acceptable range usually 1e-6 to 1e-4

Worked HQ example:
    CDI = 0.003 mg/kg/day,  RfD = 0.004 mg/kg/day
    HQ = 0.003 / 0.004 = 0.75  ->  below 1, acceptable by this route
```

Regulators compare measured concentrations against **screening levels** -
US EPA Regional Screening Levels, CETESB intervention values in Brazil,
CONAMA Resolution 420 for soil and groundwater quality, and WHO
drinking-water guideline values. Exceeding a screening level does not by
itself prove harm; it triggers a closer, site-specific risk assessment using
the CSM.

The CSM is a **living document**: as investigation data arrive it is refined,
and it directly drives remedy selection - you remediate to break the
critical source-pathway-receptor linkages.

```mermaid
graph LR
    SRC["Source leaking tank or DNAPL"] --> PATH["Pathway groundwater or vapor"]
    PATH --> REC["Receptor residents or wells"]
    REC --> EXP["Exposure and intake"]
    EXP --> RISK["Hazard quotient and cancer risk"]
    RISK --> DECISION["Remedy breaks the linkage"]
```

Remember: no source-pathway-receptor linkage means no risk; the CSM maps
those linkages and risk assessment quantifies them, driving the cleanup goal.

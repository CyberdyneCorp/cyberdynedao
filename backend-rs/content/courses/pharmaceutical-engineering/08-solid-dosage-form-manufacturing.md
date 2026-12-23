# Solid dosage form manufacturing

Most medicines are **oral solid dosage forms** - tablets and capsules -
because they are stable, cheap, precise, and easy for patients to take.
Turning a fine API powder into a robust tablet is **secondary
manufacturing**, and it is a materials-handling problem as much as a
chemical one.

A tablet is mostly **excipients** - inactive ingredients that each do a
job:

- **Filler / diluent** (e.g. lactose, microcrystalline cellulose) - bulk
  the tablet to a usable size.
- **Binder** - hold the granule together.
- **Disintegrant** - make the tablet break apart in the gut so the API
  can dissolve.
- **Lubricant** (e.g. magnesium stearate) - stop powder sticking to the
  press.
- **Glidant** - improve powder flow.

The core challenge is **blend uniformity and flow**: every tablet must
contain the right dose (**content uniformity**), which means the API must
be evenly distributed in a powder that flows consistently into the tablet
press. Fine, cohesive API powders flow badly and segregate - so we often
**granulate** first, building small particles into larger, free-flowing,
uniform granules.

The two main routes:

```mermaid
graph TD
    API["API plus excipients"] --> ROUTE{"Powder flows and compresses well"}
    ROUTE -->|"yes"| DC["Direct compression"]
    ROUTE -->|"no"| GRAN["Granulate"]
    GRAN --> WET["Wet granulation add liquid"]
    GRAN --> DRY["Dry granulation roller compaction"]
    WET --> BLEND["Blend with lubricant"]
    DRY --> BLEND
    DC --> BLEND
    BLEND --> PRESS["Tablet press compression"]
    PRESS --> COAT["Film coating optional"]
```

- **Direct compression** - blend the powders and press. Simplest, but
  needs materials that already flow and compress well.
- **Wet granulation** - add a binder liquid, form granules, dry, mill.
  Robust for poorly-flowing or low-dose APIs.
- **Dry granulation (roller compaction)** - compact into ribbons, mill
  into granules. For moisture- or heat-sensitive materials.

Then **compression** on a rotary press, and optional **film coating**.

Dose and content uniformity are the acceptance gate. A worked dose check:

```text
Tablet potency and uniformity:

  Target dose             = 200 mg API per tablet
  Blend assay             = 40.0 mg API per 100 mg blend  (40.0 percent w/w)
  Tablet target weight    = 200 / 0.40 = 500 mg

  Content uniformity (USP): sample 10 tablets, each 85 to 115 percent of
  label claim, and acceptance value (AV) <= 15.0.
  A tablet assaying 180 mg = 180/200 = 90 percent -> within 85 to 115.
```

Remember: a tablet is engineered particles and excipients pressed into a
dose - flow, blend uniformity, and disintegration decide whether it
delivers the API correctly.

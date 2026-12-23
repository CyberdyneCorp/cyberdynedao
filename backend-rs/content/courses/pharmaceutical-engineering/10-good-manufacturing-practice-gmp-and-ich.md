# Good Manufacturing Practice (GMP) and ICH

Making the right molecule is not enough - you must **prove** you made it
correctly, every time. **Good Manufacturing Practice (GMP)** is the body
of regulation that ensures medicines are consistently produced and
controlled to quality standards. It is enforced by agencies (FDA, EMA and
others) and is the legal condition for selling a medicine.

GMP is often summarized by principles - the essence:

- **Written procedures** - everything is done to an approved procedure
  (an SOP or batch record).
- **Records prove it happened** - "if it is not documented, it did not
  happen." A **batch record** captures who did what, when, with which
  materials and equipment.
- **Validation** - processes, equipment and cleaning are validated to show
  they reliably do what they should before routine use.
- **Traceability** - every material is identified and traceable; every
  batch can be traced forward and back.
- **Quality unit independence** - an independent quality function releases
  (or rejects) each batch; the people who make it do not sign off on it
  alone.
- **Data integrity** - records must be **ALCOA**: Attributable, Legible,
  Contemporaneous, Original, Accurate.

```mermaid
graph TD
    SOP["Approved procedures SOPs"] --> MFG["Manufacture to the procedure"]
    MFG --> REC["Batch record captures everything"]
    REC --> QC["QC testing against specifications"]
    QC --> QA["Independent quality review"]
    QA --> REL{"Meets all specifications"}
    REL -->|"yes"| SHIP["Release batch"]
    REL -->|"no"| REJ["Reject or investigate"]
```

Above national GMP sits **ICH** - the International Council for
Harmonisation - which writes harmonized technical guidelines so a common
standard applies across regions. The quality (Q) series is core:

```text
Key ICH quality guidelines:

  Q1A/Q1B    Stability testing (shelf life, conditions)
  Q2         Analytical procedure validation
  Q3A/Q3B    Impurities in drug substance / drug product
  Q6A        Specifications - tests and acceptance criteria
  Q7         GMP for active pharmaceutical ingredients
  Q8         Pharmaceutical development (Quality by Design)
  Q9         Quality risk management
  Q10        Pharmaceutical quality system
  Q13        Continuous manufacturing
```

Remember: GMP turns "we made a good batch" into "we can prove every batch
is good" - through procedures, records, validation, and an independent
quality unit; ICH harmonizes the standard globally.

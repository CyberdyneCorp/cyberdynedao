# The EIA process and licensing stages

EIA is a **sequence of stages**, and environmental **licensing** is the
administrative track that runs alongside it. In Brazil, CONAMA Resolution
**237/1997** defines three licenses issued in order, each answering a
different question:

- **Preliminary License (LP)** - is the project viable, in this location,
  in principle? Granted at the planning phase, based on the EIA. It
  approves the concept and sets the conditions to design against.
- **Installation License (LI)** - may construction begin? Granted once the
  detailed environmental programs are approved. It authorizes building.
- **Operation License (LO)** - may the project run? Granted after checking
  that the required measures and programs are in place. It permits
  operation, and is renewed periodically.

The technical study behind the LP is the **EIA/RIMA**: the **EIA** is the
full technical assessment; the **RIMA** (Environmental Impact Report) is
its plain-language public summary.

The overall flow - proposal, screening, scoping, baseline, impact
prediction, significance, mitigation, reporting, review, decision, then
monitoring - is universal. NEPA in the US and EU Directive 2011/92
describe the same logic under different names.

```mermaid
graph LR
    PROP["Project proposal"] --> SCR["Screening"]
    SCR --> SCOPE["Scoping"]
    SCOPE --> BASE["Baseline diagnosis"]
    BASE --> PRED["Impact prediction"]
    PRED --> SIG["Significance evaluation"]
    SIG --> MIT["Mitigation and programs"]
    MIT --> RIMA["EIA and RIMA report"]
    RIMA --> REV["Public review and decision"]
    REV --> MON["Monitoring during operation"]
```

The three licenses map onto that flow:

```text
Planning phase   --> EIA/RIMA study --> Preliminary License (LP)
Detailed design  --> Environmental programs --> Installation License (LI)
Ready to operate --> Compliance check --> Operation License (LO)
```

Remember: EIA is the study; licensing is the permit sequence. Each license
gates the next phase, so an impact missed early is far more expensive to
fix later.

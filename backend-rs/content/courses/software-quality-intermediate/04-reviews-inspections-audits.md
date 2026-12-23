# Reviews, inspections & audits

Testing runs the code; **static** quality techniques examine the work *without*
running it — and they catch a different, often cheaper-to-fix, class of problems
(unclear requirements, design flaws, standards violations). These are core QA
activities:

- **Walkthrough** — the author informally guides peers through the artifact to
  gather feedback. Low ceremony.
- **Technical review** — peers evaluate the work against requirements and
  standards; more structured than a walkthrough.
- **Inspection** — the most formal: defined roles (author, moderator, reader,
  scribe), entry/exit criteria, checklists, and logged defects with metrics
  (Fagan inspections). Highly effective at finding defects early.
- **Audit** — an **independent** check that the *process and standards were
  actually followed* (a compliance/QA lens), not primarily a defect hunt.

```mermaid
flowchart LR
  W["Walkthrough (informal)"] --> R["Technical review (structured)"]
  R --> I["Inspection (formal, roles + checklist)"]
  I --> A["Audit (independent process check)"]
```

The key insight: these techniques **shift defect detection left**, to phases
*before* code even runs, where fixing is dramatically cheaper:

```plot
{"title": "Relative cost to fix a defect by phase", "xLabel": "phase (requirements → design → code → test → production)", "yLabel": "relative cost", "xRange": [0, 4], "yRange": [0, 90], "functions": [{"expr": "3^x", "label": "cost grows roughly exponentially", "color": "#dc2626"}]}
```

A defect caught in a requirements review costs a fraction of the same defect
escaping to production. Reviews and inspections are some of the highest-ROI
quality activities a team can adopt — and unlike dynamic testing, they work on
documents and designs, not just running code.

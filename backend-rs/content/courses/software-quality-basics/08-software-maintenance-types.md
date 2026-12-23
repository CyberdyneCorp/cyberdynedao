# Software maintenance types

Software keeps evolving after it ships. **Maintenance** is classified by the
*reason* for the change — four classic types:

- **Corrective** — fixes defects, failures, or non-conformities found after
  delivery or during use.
- **Adaptive** — adapts the software to changes in its environment: a new
  operating system, a law, a third-party API, infrastructure.
- **Perfective** — improves performance or usability, or adds desired
  functionality (the software still "works", but you make it better).
- **Preventive** — improves the internal structure to **avoid future problems**
  (refactoring, hardening) before they ever become failures.

```mermaid
mindmap
  root(("Maintenance"))
    Corrective
      "Fix defects / non-conformities"
    Adaptive
      "New OS, law, API, infra"
    Perfective
      "Improve performance / add features"
    Preventive
      "Improve structure to avoid future issues"
```

**Exam tip.** The keyword that pins each type:

- "corrects defects / faults" → **corrective**
- "adapts to environment changes (OS, law, API)" → **adaptive**
- "improves performance / adds wanted features" → **perfective**
- "improves internal structure to avoid future problems" → **preventive**

A common mistake is collapsing *perfective* and *preventive*: perfective is
about **outward improvement** (faster, nicer, more features) while preventive is
about **inward structural health** (so problems don't arise later). Mature teams
budget for *all four* — neglecting preventive maintenance is what slowly turns a
healthy codebase into legacy.

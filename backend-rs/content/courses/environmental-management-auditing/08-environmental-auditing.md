# Environmental auditing

An **environmental audit** is a *systematic, documented, independent and
objective* examination of evidence to determine whether the EMS conforms to
planned arrangements and is effectively implemented. **ISO 19011** gives the
guidelines for auditing management systems - the same discipline applies
whether the audit is **internal** (first party), **supplier** (second
party), or **certification** (third party).

The key principle is **conformity assessed against a criterion, using
objective evidence**:

- **Audit criteria** - the yardstick: ISO 14001 clauses, legal
  requirements, the organization's own procedures.
- **Objective evidence** - records, interviews, observation, measurements.
- **Audit finding** - the result of comparing evidence to criteria; a
  finding is a **conformity** or a **nonconformity** (major or minor), or
  an **opportunity for improvement**.

Auditors must be **independent of the activity audited** and **competent**;
they gather a **representative sample** because you cannot check everything.
A finding is only valid if it is **traceable to evidence** - "you said X;
the procedure requires Y; record Z shows neither" - never opinion.

```text
Audit trail for one finding
------------------------------------------------------------
Criterion : ISO 14001 cl. 9.1 - monitoring of significant aspects
Evidence  : Effluent pH log has no entries for 12-18 March
Finding   : Minor nonconformity - monitoring not performed as
            required by procedure PR-07
Action    : Root-cause + corrective action, verified at next audit
```

```mermaid
graph LR
    PLAN["Plan audit scope and criteria"] --> COLLECT["Collect objective evidence"]
    COLLECT --> COMPARE["Compare evidence to criteria"]
    COMPARE --> FIND["Record findings"]
    FIND --> REPORT["Report and rate nonconformities"]
    REPORT --> CAPA["Corrective action and follow up"]
```

Remember: an audit is not fault-finding for its own sake - it is a
**structured comparison of evidence against criteria** that feeds the
corrective-action and improvement machinery.

# Health and safety management on site

No schedule or budget matters if people are harmed building it.
Construction is a high-hazard industry, and **health and safety
management** is both a legal duty and a core management function. In
Brazil it is framed by the **Normas Regulamentadoras (NR)**, notably
**NR-18** (construction), **NR-35** (work at height), **NR-6** (personal
protective equipment) and **NR-12** (machinery), alongside international
frameworks such as **ISO 45001**.

The professional approach is **prevention through a hierarchy of
controls** - always prefer measures that remove the hazard over those that
merely protect the worker:

- **Elimination** - remove the hazard (design out a hazardous task).
- **Substitution** - replace it with something safer.
- **Engineering controls** - guardrails, edge protection, mechanized lifting.
- **Administrative controls** - permits to work, training, signage, sequence.
- **PPE** - helmet, harness, boots - the **last** line, not the first.

The engine is **risk assessment**: identify hazards, assess each by
**likelihood** and **severity**, prioritize, and apply controls to the top
risks. A simple **risk matrix** ranks them:

```text
Risk score = Likelihood (1-5) * Severity (1-5)

Hazard                     L   S   Score   Priority
Fall from slab edge        4   5    20     Critical - edge protection now
Struck by crane load       2   5    10     High - exclusion zone, banksman
Manual handling strain     4   2     8     Medium - mechanize, train
Trip on cable runs         3   1     3     Low - housekeeping

Act on highest scores first; re-score after controls (residual risk).
```

Key site instruments include the **PCMAT/PGR** (safety programme), the
daily **DDS** toolbox talks, the **CIPA** workers' safety committee,
permits to work for high-risk tasks, and **leading indicators** (near-miss
reports, audits) rather than only reacting to injury statistics.

```mermaid
graph TD
    ID["Identify hazards"] --> ASSESS["Assess likelihood and severity"]
    ASSESS --> RANK["Rank on risk matrix"]
    RANK --> ELIM["Eliminate or substitute"]
    ELIM --> ENG["Engineering controls"]
    ENG --> ADMIN["Administrative controls"]
    ADMIN --> PPE["PPE last line"]
    PPE --> MONITOR["Monitor audit and improve"]
    MONITOR --> ID
```

Remember: safety is managed, not hoped for - assess risk, apply the
hierarchy of controls with PPE as the last resort, comply with the NR
framework, and lead with near-misses so you learn before, not after,
someone is hurt.

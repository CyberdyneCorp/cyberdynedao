# Environmental liabilities

An **environmental liability** (passivo ambiental) is an obligation - often
future and uncertain - to remediate damage or restore the environment: a
contaminated site, an abandoned tailings dam, soil and groundwater
pollution, or the closure and rehabilitation of a facility. It is both an
environmental problem and, increasingly, a **line on the balance sheet**.

The core management flow for a contaminated site follows a **conceptual
site model** and the **source-pathway-receptor** logic - a risk exists only
when all three are linked:

- **Source** - the contamination (a leaking tank, a landfill).
- **Pathway** - how it travels (groundwater flow, dust, direct contact).
- **Receptor** - who or what is exposed (a well, a river, residents).

Break any link and you break the risk. Investigation (Phase I desktop ->
Phase II intrusive sampling -> detailed risk assessment) tells you whether
remediation is needed and how much.

```text
Provision for a contaminated-site liability (simplified)
------------------------------------------------------------
Estimated remediation cost (undiscounted) : R$ 4,000,000
Expected timing                           : over 5 years
Discount rate                             : 6 percent per year
Present value provision  = 4,000,000 / (1.06 ^ 5)
                         = 4,000,000 / 1.3382
                         = R$ 2,988,000  (approx.)
```

A **provision** is recognized when a past event creates a present
obligation that is probable and can be estimated - the estimate is
**discounted to present value** for long-dated cleanups. Under the
polluter-pays principle, liability can attach to the operator, the
landowner, and successors, so liabilities discovered in due diligence
directly affect deal value.

```mermaid
graph LR
    SRC["Source contamination"] --> PATH["Pathway of migration"]
    PATH --> REC["Receptor exposed"]
    REC --> RISK["Unacceptable risk"]
    RISK --> REMED["Remediate or break pathway"]
    RISK --> PROV["Provision on balance sheet"]
```

Remember: manage liabilities with the **source-pathway-receptor** model -
remediate or interrupt a link - and recognize the cost as a **discounted
provision**, because ignored liabilities compound financially and legally.

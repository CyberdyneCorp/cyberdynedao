# Environmental legislation and licensing (an overview)

Engineering choices are bounded by **law**. Two things every environmental
engineer must read: the **standards** that set numeric limits, and the
**licensing process** that authorises a project to operate.

**Standards** come in layers - international guidance, national law, and
technical norms:

- **International** - WHO drinking-water and air-quality guidelines; ISO
  standards such as **ISO 14001** (environmental management systems).
- **National** - in Brazil, **CONAMA** resolutions set water-body
  classifications and effluent/air limits; the US relies on EPA rules under
  the Clean Water and Clean Air Acts and drinking-water regulations.
- **Technical norms** - **ABNT NBR** standards specify how to build and
  test (for example NBR 7229 for septic tanks); analogous to ASTM/EN
  elsewhere.

**Environmental licensing** is the permit pathway. In the Brazilian model
it runs in three stages, and most countries have an equivalent sequence:

1. **Preliminary license (LP)** - approves the project's location and
   concept, usually after an **environmental impact assessment (EIA/RIMA)**.
2. **Installation license (LI)** - authorises construction to the approved
   design and mitigation plan.
3. **Operation license (LO)** - authorises running the facility, with
   monitoring conditions attached; it is renewed periodically.

```mermaid
graph LR
    EIA["Impact assessment EIA"] --> LP["Preliminary license"]
    LP --> LI["Installation license"]
    LI --> LO["Operation license"]
    LO --> MON["Monitoring and renewal"]
    MON --> LO
```

A crosscutting principle behind the whole system is **the polluter pays**:
the party causing pollution bears the cost of preventing and remediating
it. Alongside it, the **precautionary principle** says a lack of full
scientific certainty is not a reason to postpone action against serious
harm.

A compliance check is a simple table lookup - measure, then compare to the
applicable limit:

```text
Parameter        Measured   Limit (illustrative)   Status
  BOD, effluent   45 mg/L    <= 60 mg/L or 80% rem   OK
  pH, effluent    9.4        5 to 9                   EXCEEDANCE
  PM10, air       120 ug/m3  <= 50 ug/m3 (WHO 24h)    EXCEEDANCE
```

Remember: know your numeric limits and your license stage. Design has to
satisfy the standard, and the project cannot legally operate without the
operating license and its monitoring conditions.

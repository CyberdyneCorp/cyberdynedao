# Environmental programs and monitoring

Predictions and promises are worthless without follow-through. The EIA's
commitments are turned into **environmental programs** collected in a
**Basic Environmental Project (PBA)**, and their delivery is verified by
**monitoring**. This is the bridge from the study to real operation, and it
underpins the Installation and Operation licenses.

Typical programs on a large project include:

- **Environmental monitoring** - water quality, air, noise, groundwater
  levels, tracked against the baseline over time.
- **Fauna and flora programs** - rescue and relocation of wildlife during
  clearing, seedling nurseries and reforestation, monitoring of indicator
  species.
- **Erosion and sediment control**, effluent and **waste management**.
- **Environmental education** and **community communication** programs.
- **Emergency and risk-management** plans.

Monitoring only works if it is designed to **detect change against
thresholds**. Each indicator gets a limit, a sampling frequency, and a
**trigger** for action:

```text
MONITORING PLAN (extract)
Indicator          | Limit (standard)      | Frequency | If exceeded
-------------------|-----------------------|-----------|-------------------
Turbidity downstream| 100 NTU (CONAMA 357) | Monthly   | Stop earthworks, inspect
Effluent BOD       | 60 mg/L or 80 pct rem | Weekly    | Adjust treatment
Ambient noise night| 55 dB(A) NBR 10151    | Quarterly | Restrict night works
Reforestation      | 80 percent survival   | Biannual  | Replant failures
```

A simple compliance check on a monitored series:

```python
turbidity = [42, 55, 61, 118, 47]     # monthly NTU downstream
limit = 100
breaches = [i for i, v in enumerate(turbidity, 1) if v > limit]
print(breaches)   # [4]  -> month 4 exceeded, triggers corrective action
```

Programs feed an **Environmental Management System (ISO 14001)**, whose
**Plan-Do-Check-Act** cycle mirrors monitoring: set objectives, operate,
measure against them, and correct. Monitoring reports are what the agency
reviews to grant and renew the Operation License.

```mermaid
graph LR
    EIA["EIA commitments"] --> PBA["Environmental programs PBA"]
    PBA --> DO["Operate and control"]
    DO --> MON["Monitor indicators"]
    MON --> Q1{"Within limits"}
    Q1 -->|"yes"| REPORT["Report and renew license"]
    Q1 -->|"no"| CORR["Corrective action"]
    CORR --> DO
```

Remember: programs turn EIA promises into obligations, and monitoring with
clear thresholds and triggers is what proves - during operation - that the
predictions and mitigation actually hold.

# Objectives, targets and indicators

A policy commitment is worthless until it becomes a **number you track**.
ISO 14001 requires **environmental objectives** at relevant functions and
levels, consistent with the policy and, crucially, **measurable** where
practicable. **ISO 14031** (environmental performance evaluation) gives the
vocabulary of **indicators**.

Three families of indicator:

- **Management Performance Indicators (MPIs)** - how well the system runs:
  percent of audits closed on time, training hours, number of open
  nonconformities.
- **Operational Performance Indicators (OPIs)** - the physical performance:
  energy per unit, water per unit, waste per unit, emissions per unit.
- **Environmental Condition Indicators (ECIs)** - the state of the
  environment itself: ambient river BOD, local air PM concentration.

Good objectives are **SMART** and usually expressed as **intensity**
(normalized) figures so they stay comparable as output changes. A typical
operational indicator is a simple intensity ratio:

```text
Energy intensity  =  Total energy used (kWh)  /  Units of production
Water intensity   =  Total water used (m3)    /  Units of production
Carbon intensity  =  Total CO2e (t)           /  Units of production

Worked example
  Energy used this year        =  1,250,000 kWh
  Units produced               =    500,000 units
  Energy intensity             =  2.5 kWh per unit
  Prior year intensity         =  2.9 kWh per unit
  Improvement                  =  (2.9 - 2.5) / 2.9  =  13.8 percent
```

```python
def energy_intensity(total_kwh: float, units: float) -> float:
    # kWh consumed per unit of production
    return total_kwh / units


def pct_reduction(prior: float, current: float) -> float:
    # percent improvement of an intensity indicator, positive is better
    return (prior - current) / prior * 100.0


intensity = energy_intensity(1_250_000, 500_000)   # 2.5 kWh/unit
saving = pct_reduction(2.9, intensity)             # 13.8 percent
```

```mermaid
graph TD
    POL["Policy commitment"] --> OBJ["Set measurable objective"]
    OBJ --> IND["Choose indicator MPI OPI ECI"]
    IND --> BASE["Set baseline and target"]
    BASE --> TRACK["Track and normalize"]
    TRACK --> REVIEW["Review against target"]
    REVIEW --> OBJ
```

Remember: turn each policy commitment into a **measurable objective** with
a **baseline, a target, and an indicator** - preferably an intensity ratio
that survives changes in production volume.

# Process safety management and inherent safety

**Process Safety Management (PSM)** is the management system that keeps
hazardous processes under control over their whole life. It is codified in
**OSHA 29 CFR 1910.119** (US), the **Seveso III Directive** (EU), and the
CCPS **Risk Based Process Safety (RBPS)** framework. Rather than a single
device, PSM is a set of interlocking **elements** - for example: process
safety information, process hazard analysis, operating procedures,
management of change, mechanical integrity, pre-startup safety review,
emergency planning, and incident investigation. A gap in any element
(often **management of change**) shows up again and again in major
accident reports.

The most powerful idea sits underneath PSM: **inherent safety**. Instead
of adding protection to a dangerous process, you make the process **less
dangerous by design** so the hazard is smaller or absent. Trevor Kletz
summed it up: **"What you do not have cannot leak."** The four classic
principles:

- **Minimize** - use smaller inventories of hazardous material (intensify).
- **Substitute** - replace a hazardous material with a safer one.
- **Moderate** - use less hazardous conditions (lower pressure, dilution).
- **Simplify** - remove complexity and error-prone equipment.

There is a **hierarchy of controls**: inherent measures are most reliable
because they cannot be defeated, then passive engineered protection (a
dike, a thicker vessel), then active engineered protection (a trip, a
relief valve), then procedural controls (a checklist), which are weakest
because they depend on people every time.

```mermaid
graph TD
    HAZ["Hazard identified"] --> INH["Inherent - remove or reduce hazard"]
    INH --> PAS["Passive - dike or robust vessel"]
    PAS --> ACT["Active - trips and relief valves"]
    ACT --> PROC["Procedural - checklists and training"]
    INH --> BEST["Most reliable at top"]
    PROC --> WEAK["Weakest at bottom"]
```

A worked judgement of inherent safety, minimizing inventory:

```text
Reactor A: batch stores 20,000 kg of chlorine intermediate on site.
Reactor B: continuous process, holdup 200 kg, made just in time.

Potential release inventory:  A = 20,000 kg   B = 200 kg
Ratio                         A / B = 100x smaller worst case for B

Inherent principle applied: MINIMIZE (intensification).
Design B is inherently safer - the worst credible release is 100x
smaller, so every downstream protection layer has less to contain.
```

Remember: PSM is the system that manages the hazard; inherent safety is
the strategy that shrinks the hazard before any protection is needed.


# Molecular pathogenesis and virulence

A **pathogen** causes disease; **virulence** measures how severely. Infection is
a multistep program: adhere, invade or colonise, evade host defences, acquire
nutrients (notably iron via **siderophores**), and damage the host. The genes
encoding these traits often cluster in **pathogenicity islands** acquired by
horizontal transfer.

```mermaid
flowchart LR
  ADH["Adhesion (pili, adhesins)"] --> COL["Colonization / invasion"]
  COL --> EVA["Immune evasion (capsule, antigenic variation)"]
  EVA --> DAM["Damage (toxins, secretion systems)"]
  DAM --> DIS["Disease"]
```

**Toxins** are key weapons. **Exotoxins** are secreted proteins, classically
**AB toxins** (a B subunit binds the host receptor; an A subunit is the enzyme),
such as diphtheria, cholera and botulinum toxin. **Endotoxin** is
lipopolysaccharide (LPS), released from Gram-negative walls, triggering
inflammation and septic shock. **Secretion systems** (Type III/IV) inject
effectors directly into host cells.

Virulence is quantified by the **LD50** (dose lethal to 50% of hosts) or
**ID50** (infectious dose); the dose-response is sigmoidal on a log-dose axis:

```plot
{"title": "Dose-response: probability of infection", "xLabel": "log dose of pathogen", "yLabel": "fraction infected", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "ID50 at half-maximal", "color": "#2563eb"}]}
```

A lower LD50/ID50 means a more virulent organism — fewer cells needed to cause
disease.

**Next:** how antimicrobials act.

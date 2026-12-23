# Nutrient removal (nitrogen and phosphorus)

Removing BOD is not enough when the receiving water is sensitive:
**nitrogen (N)** and **phosphorus (P)** are nutrients that cause
**eutrophication** - algal blooms that strip oxygen and kill aquatic life.
Advanced (tertiary) treatment targets them specifically.

**Nitrogen** is removed biologically in two linked steps:

- **Nitrification** - under **aerobic** conditions, slow-growing
  autotrophic bacteria oxidize ammonia to nitrate:
  ammonia -> nitrite -> nitrate. It needs oxygen and a long sludge age.
- **Denitrification** - under **anoxic** conditions (no free oxygen but
  nitrate present), heterotrophs use nitrate as their oxygen source and
  release it as **nitrogen gas** to the atmosphere. It needs a carbon
  source.

Plants combine these in configurations like the **MLE (Modified
Ludzack-Ettinger)** process: an **anoxic** zone first, then an **aerobic**
zone, with nitrate-rich mixed liquor recycled back to the anoxic zone.

**Phosphorus** is removed two ways, often together:

- **Chemical precipitation** - dose a metal salt (alum or ferric
  chloride); phosphate precipitates as an insoluble solid removed with the
  sludge.
- **Enhanced Biological Phosphorus Removal (EBPR)** - alternate anaerobic
  and aerobic zones select for **PAOs (phosphorus-accumulating
  organisms)** that take up P far beyond their normal need and carry it
  out in the wasted sludge.

```text
Design example - alum dose for phosphorus removal

Given:
  Q = 3,200 m3/day
  P to remove = 6 mg/L (from 8 down to 2 mg/L)
  Molar dose ratio (practical) = 1.5 mol Al per mol P

Molar masses:  P = 31 g/mol,  Al = 27 g/mol
Mass ratio Al:P needed = 1.5 x (27 / 31) = 1.31 g Al per g P

Aluminium required:
  = 1.31 x 6 mg/L x 3,200 m3/day
  = 1.31 x 6 x 3,200 g/day = 25,152 g/day = about 25 kg Al/day
```

```mermaid
graph LR
    IN["Influent with N and P"] --> ANOX["Anoxic zone denitrification"]
    ANOX --> AER["Aerobic zone nitrification"]
    AER --> REC["Nitrate recycle to anoxic zone"]
    REC --> ANOX
    AER --> CHEM["Dose metal salt for phosphorus"]
    CHEM --> OUT["Low nutrient effluent"]
```

Remember: nitrogen leaves as gas via nitrification then denitrification;
phosphorus leaves in the sludge via chemical precipitation or biological
uptake. Both protect the receiving water from eutrophication.

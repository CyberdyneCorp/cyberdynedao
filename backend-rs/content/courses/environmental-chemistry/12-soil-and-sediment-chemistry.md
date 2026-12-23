# Soil and sediment chemistry

Soils and sediments are the environment's most **chemically reactive
solids**. Their surfaces - clays, iron and manganese oxides, and organic
matter - hold and release nutrients, metals, and pollutants, acting as
both a sink and a delayed source.

The dominant property is **cation exchange capacity (CEC)**: negatively
charged surface sites that hold exchangeable cations (Ca2+, Mg2+, K+,
Na+, and acidic Al3+ and H+). CEC governs fertility and how tightly metals
are retained:

```text
CEC = sum of exchangeable cation charges  (cmol_c per kg of soil)

Base saturation = (Ca + Mg + K + Na) / CEC  x 100 percent
  High base saturation -> fertile, near-neutral soil
  Low base saturation  -> acidic soil dominated by Al3+ and H+

Typical CEC:
  sandy soil        3 to 5   cmol_c/kg   (low retention)
  clay or organic   25 to 40 cmol_c/kg   (high retention)
```

**pH is the master variable** of soil chemistry. It controls metal
mobility through a simple rule of thumb: most metal cations are **more
soluble and mobile in acidic soil** and are immobilised as pH rises toward
neutral, where they precipitate as hydroxides or sorb strongly.

```text
Metal hydroxide solubility falls sharply with pH, e.g.:
  Pb^2+  +  2 OH-  <->  Pb(OH)2(s)

Rule of thumb: for a divalent metal hydroxide, free-metal solubility
falls roughly 100-fold per unit rise in pH (two OH- consumed per metal).
This is why liming (raising pH) is a standard remediation to lock down
lead and cadmium in contaminated soil.
```

Redox status matters too. In **waterlogged, anoxic sediment**, iron and
manganese oxides dissolve (reductive dissolution), releasing the metals
and arsenic they had sorbed - the mechanism behind arsenic contamination
of groundwater in reduced aquifers.

```mermaid
graph TD
    SURF["Reactive surfaces clays oxides organics"] --> CEC["Cation exchange capacity"]
    CEC --> HOLD["Holds Ca Mg K and metals"]
    PH["Soil pH master variable"] --> MOBILE["Acidic soil metals mobile"]
    PH --> LOCK["Neutral to alkaline metals locked"]
    REDOX["Anoxic waterlogging"] --> DISSOLVE["Oxides dissolve release metals and arsenic"]
```

Standards reflect this: CONAMA 420 and US EPA regional screening levels set
soil quality thresholds, and remediation often means adjusting pH or redox
to shift metals from mobile to immobile forms.

Remember: soil holds contaminants through CEC and surface sorption, pH is
the master switch on metal mobility, and changing redox in wet sediment can
suddenly release what was locked away.

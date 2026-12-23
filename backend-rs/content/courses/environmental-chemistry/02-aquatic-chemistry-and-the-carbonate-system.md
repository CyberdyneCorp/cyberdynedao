# Aquatic chemistry and the carbonate system

Almost every question about natural water comes back to the **carbonate
system** - the coupled equilibria of carbon dioxide, carbonic acid,
bicarbonate and carbonate. It sets the **pH** of most fresh and marine
waters and gives them the capacity to resist change.

Carbon dioxide from the air (and from respiration) dissolves and hydrates:

```text
CO2(g)  +  H2O  <->  H2CO3        (dissolution and hydration)
H2CO3        <->  H+  +  HCO3-     pKa1 = 6.35  (25 C)
HCO3-        <->  H+  +  CO3^2-    pKa2 = 10.33 (25 C)
```

Because pKa1 is 6.35 and pKa2 is 10.33, in the typical natural-water
range of pH 6.5 to 8.5 the dominant species is **bicarbonate (HCO3-)**.
Below pH 6.35 dissolved CO2 dominates; above pH 10.33 carbonate does.

**Alkalinity** is the water's acid-neutralising capacity - the amount of
strong acid needed to bring it to the carbonic-acid endpoint. In most
waters it is carbonate alkalinity:

```text
Alkalinity ~= [HCO3-] + 2*[CO3^2-] + [OH-] - [H+]   (equivalents per litre)

Worked example - a river at pH 8.0:
  measured alkalinity = 2.0 meq/L (about 100 mg/L as CaCO3)
  at pH 8.0, [CO3^2-] and [OH-] are tiny, so:
      [HCO3-] ~= 2.0 mmol/L
  A dose of 1.0 meq/L of strong acid consumes half the bicarbonate,
  and because the water is buffered the pH barely moves - that is the
  practical meaning of alkalinity as buffering.
```

The **buffer** works because adding acid converts HCO3- to CO2 and adding
base converts it to CO3^2-, soaking up the change. This is why a river
with 100 mg/L alkalinity as CaCO3 shrugs off an acid input that would
crash the pH of pure water. WHO and CONAMA both use pH and alkalinity as
core water-quality indicators for exactly this reason.

```mermaid
graph LR
    CO2["Dissolved CO2"] --> H2CO3["Carbonic acid"]
    H2CO3 --> HCO3["Bicarbonate dominant pH 6.5 to 8.5"]
    HCO3 --> CO3["Carbonate above pH 10.3"]
    HCO3 --> BUFFER["Buffers against acid and base"]
    BUFFER --> ALK["Alkalinity acid neutralising capacity"]
```

Remember: the carbonate system sets pH and supplies alkalinity; know
which species dominates at a given pH and you can predict how a water will
respond to an acid or base load.

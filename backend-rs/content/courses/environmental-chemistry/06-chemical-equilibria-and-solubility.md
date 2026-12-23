# Chemical equilibria and solubility

Whether a metal stays dissolved or drops out as a solid, whether a mineral
weathers or precipitates - these are questions of **chemical equilibrium**.
The key tool is the **solubility product**, Ksp, the equilibrium constant
for a solid dissolving into its ions.

For a salt that dissolves as MmXn:

```text
MmXn(s)  <->  m*M^n+  +  n*X^m-
Ksp = [M^n+]^m * [X^m-]^n     (activities, approximated as concentrations)

Worked example - will calcium carbonate precipitate?
  Ksp(CaCO3, calcite) = 3.3e-9 at 25 C
  A water has [Ca^2+] = 1.0e-3 M and [CO3^2-] = 5.0e-5 M
  Ion activity product IAP = [Ca^2+]*[CO3^2-] = 1.0e-3 * 5.0e-5 = 5.0e-8

  Saturation index  SI = log10(IAP / Ksp) = log10(5.0e-8 / 3.3e-9)
                       = log10(15.2) = +1.18

  SI > 0  -> supersaturated, CaCO3 tends to precipitate (scaling)
  SI = 0  -> at equilibrium
  SI < 0  -> undersaturated, the solid dissolves
```

The **saturation index (SI)** is how practitioners read solubility in the
field: it tells a water-treatment engineer whether a pipe will scale up
with calcium carbonate or corrode. The Langelier Index used in drinking
water is exactly this idea applied to calcite.

Several factors shift these equilibria:

- **pH** - controls speciation; carbonate rises with pH, so CaCO3 is far
  less soluble in alkaline water. Metal hydroxides precipitate as pH rises.
- **Common-ion effect** - adding a shared ion (more CO3^2-) pushes the
  equilibrium toward the solid, lowering solubility.
- **Complexation** - ligands (chloride, natural organic matter) can keep a
  metal in solution far above its simple Ksp would predict.
- **Temperature** - most salts dissolve more at higher T, but calcite is
  unusual and precipitates more when heated (hence kettle scale).

```mermaid
graph LR
    SOLID["Solid mineral"] --> IONS["Dissolved ions"]
    IONS --> IAP["Ion activity product"]
    IAP --> SI["Saturation index vs Ksp"]
    SI --> PPT["Above zero precipitates"]
    SI --> DISS["Below zero dissolves"]
    PH["pH and complexation"] --> IONS
```

Remember: compute the ion activity product, compare it to Ksp through the
saturation index, and you can predict whether a solid forms or dissolves -
the basis of scaling, corrosion, and mineral weathering.

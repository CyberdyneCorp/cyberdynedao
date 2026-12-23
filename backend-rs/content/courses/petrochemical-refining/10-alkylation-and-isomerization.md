# Alkylation and isomerization

The FCC and reformer make good gasoline, but a modern gasoline pool also
needs high-octane, **low-vapor-pressure, low-aromatic** blendstock -
especially as regulations cap benzene and volatility. Two acid-catalyzed
units build premium blendstock from light molecules.

**Alkylation** combines a light **olefin** (propylene, butylene from the
FCC) with **isobutane** over a strong acid catalyst - **hydrofluoric
(HF)** or **sulfuric acid**, or newer solid-acid catalysts - to make
**alkylate**, a mixture of branched, highly isomerized paraffins.
Alkylate is a refiner's ideal blendstock: high octane, low vapor
pressure, no olefins, no aromatics, no sulfur.

```text
Alkylation: isobutane + butylene -> isooctane (2,2,4-trimethylpentane)

  i-C4H10  +  C4H8   ->   C8H18
  (RON of isooctane = 100, by definition the octane reference)
```

**Isomerization** rearranges straight-chain **light naphtha** (normal
pentane and hexane) into their **branched isomers**, which have much
higher octane, over a platinum or chlorided-alumina / zeolite catalyst:

```text
Isomerization: n-pentane -> isopentane

  n-C5H12  ->  i-C5H12
  RON  62         92        (a large octane gain from a simple rearrangement)
```

Both units exploit the same chemistry lesson: **branching raises octane**.
The octane number of a blend is estimated by volume-weighted blending:

```python
# Estimate pool RON by volume-weighted blending
components = [
    ("alkylate",   0.25, 96),   # (name, volume fraction, RON)
    ("reformate",  0.35, 98),
    ("isomerate",  0.15, 88),
    ("fcc_gaso",   0.25, 91),
]
pool_ron = sum(frac * ron for _name, frac, ron in components)
print(round(pool_ron, 1))   # -> 94.3 RON pool
```

```mermaid
graph TD
    OLE["Light olefins from FCC"] --> ALK["Alkylation acid catalyst"]
    IC4["Isobutane"] --> ALK
    ALK --> ALKY["Alkylate high octane"]
    LN["Light naphtha n-paraffins"] --> ISOM["Isomerization"]
    ISOM --> ISO["Isomerate high octane"]
    ALKY --> POOL["Gasoline blending pool"]
    ISO --> POOL
```

Remember: alkylation joins light olefins to isobutane for premium
alkylate; isomerization branches light paraffins for octane. Both turn
low-value light ends into clean, high-octane, low-volatility blendstock -
because branching raises octane.

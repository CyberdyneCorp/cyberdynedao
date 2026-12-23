
# The cell and the cell theory

The **cell** is the smallest unit of life: the simplest thing that can
metabolise, grow, respond and reproduce. The **cell theory**, built by Schleiden,
Schwann and refined by Virchow ("omnis cellula e cellula"), states that all
living things are made of cells, the cell is the basic unit of structure and
function, and every cell arises from a pre-existing cell.

Two great lineages exist. **Prokaryotes** (bacteria, archaea) have no
membrane-bound nucleus; their DNA sits in a nucleoid. **Eukaryotes** (protists,
fungi, plants, animals) compartmentalise functions into membrane-bound
**organelles** — nucleus, mitochondria, ER, Golgi.

```mermaid
flowchart TB
  LIFE["Cellular life"] --> PRO["Prokaryotes: no nucleus, ~1-5 um"]
  LIFE --> EUK["Eukaryotes: organelles, ~10-100 um"]
  PRO --> BACT["Bacteria"]
  PRO --> ARCH["Archaea"]
  EUK --> ANI["Animal / plant / fungi / protists"]
```

Why are cells small? Because metabolism depends on **surface area to volume
ratio**. Volume (demand) grows as $r^3$ while surface (supply) grows as $r^2$,
so $S/V = 3/r$ falls as a cell enlarges — large cells starve for membrane area.

```plot
{"title": "Surface-to-volume ratio of a spherical cell", "xLabel": "radius r (um)", "yLabel": "S/V (1/um)", "xRange": [0.5, 10], "yRange": [0, 6], "grid": true, "functions": [{"expr": "3/x", "label": "S/V = 3/r", "color": "#2563eb"}]}
```

**Next:** the membrane that defines the cell's boundary.

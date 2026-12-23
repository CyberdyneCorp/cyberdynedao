
# The seven AM process families

ISO/ASTM 52900 groups every AM technology into **seven families** by how
material is deposited and fused. Knowing the family tells you the feedstock,
typical materials and the dominant physics.

```mermaid
flowchart TB
  AM["Additive manufacturing (ISO/ASTM 52900)"] --> ME["Material extrusion (FFF/FDM)"]
  AM --> VP["Vat photopolymerization (SLA/DLP)"]
  AM --> PBF["Powder bed fusion (SLS/SLM/DMLS/EBM)"]
  AM --> MJ["Material jetting (PolyJet)"]
  AM --> BJ["Binder jetting"]
  AM --> DED["Directed energy deposition (LMD/WAAM)"]
  AM --> SL["Sheet lamination (LOM)"]
```

- **Material extrusion** — a heated nozzle lays molten thermoplastic beads
  (cheap, ubiquitous).
- **Vat photopolymerization** — a laser or projector cures liquid resin
  (smooth, high detail).
- **Powder bed fusion** — a laser/electron beam sinters or melts a powder bed
  (functional metals and polymers).
- **Material jetting** — droplets of photopolymer are jetted and UV-cured
  (multi-material, full color).
- **Binder jetting** — a liquid binder glues powder; parts are later sintered.
- **Directed energy deposition** — powder/wire is melted as it is deposited
  (repair, large metal parts).
- **Sheet lamination** — sheets are bonded and cut to shape.

Each family occupies a niche in the **resolution vs build-rate** space — finer
features generally mean slower builds:

```plot
{"title": "Resolution vs build rate (qualitative)", "xLabel": "build rate (a.u.)", "yLabel": "min feature size (mm)", "xRange": [0.5, 10], "yRange": [0, 1.2], "grid": true, "functions": [{"expr": "1/x", "label": "finer detail costs throughput", "color": "#dc2626"}]}
```

**Next:** how fused filament fabrication actually works.

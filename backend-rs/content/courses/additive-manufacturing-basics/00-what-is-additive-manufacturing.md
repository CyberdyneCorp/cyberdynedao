
# What is additive manufacturing?

**Additive manufacturing (AM)**, commonly called 3D printing, builds a part by
adding material **layer upon layer** directly from a 3D model — the opposite of
**subtractive** machining (milling, turning), which removes material from a
billet, and **formative** processes (casting, forging) that shape it in a mould.
The standard ISO/ASTM 52900 defines AM and its vocabulary.

Why does it matter? AM's cost is largely **decoupled from geometric
complexity**: an internal cooling channel or a lattice costs little more to print
than a solid block, whereas every undercut adds machining setups. This enables
part consolidation, lightweighting and one-off customization.

```mermaid
flowchart LR
  CAD["3D CAD model"] --> MESH["Tessellate -> STL / 3MF"]
  MESH --> SLICE["Slice into layers + toolpaths"]
  SLICE --> GCODE["Machine instructions (G-code)"]
  GCODE --> BUILD["Build layer by layer"]
  BUILD --> POST["Post-process: support removal, cure, finish"]
```

The trade-off appears in **build time**, which scales roughly with the number of
layers and therefore with part height $H$ divided by layer thickness $t$. Thinner
layers give finer detail but multiply the layer count:

```plot
{"title": "Layers vs layer thickness for a 50 mm part", "xLabel": "layer thickness t (mm)", "yLabel": "number of layers", "xRange": [0.05, 0.4], "yRange": [0, 1100], "grid": true, "functions": [{"expr": "50/x", "label": "N = H/t (H = 50 mm)", "color": "#2563eb"}]}
```

**Next:** the seven process families that organize all AM technologies.

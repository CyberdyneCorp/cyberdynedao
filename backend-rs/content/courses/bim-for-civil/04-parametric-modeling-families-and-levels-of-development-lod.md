# Parametric modeling, families and levels of development (LOD)

BIM objects are **parametric**: their geometry is driven by **parameters**
and **rules**, not fixed lines. Change a girder's span and its length,
weight and connection geometry update; change a wall type and every
instance follows. This is what makes a model editable and reliable rather
than a brittle drawing.

Reusable object definitions are called **families** (Revit) or **types**;
each has parameters you set per instance. A civil library might hold
families for piles, culverts, guardrails, drainage pits and pavement
build-ups.

A tiny parametric definition, expressed as code, shows the idea - the
object computes properties from its parameters:

```python
# Parametric rectangular RC beam - geometry and quantities from parameters
def rc_beam(span_m, width_mm, depth_mm, rebar_ratio=0.015):
    volume_m3 = span_m * (width_mm / 1000) * (depth_mm / 1000)
    concrete_kg = volume_m3 * 2400          # C30/37 density
    steel_kg = volume_m3 * rebar_ratio * 7850
    return {"volume_m3": round(volume_m3, 3),
            "concrete_kg": round(concrete_kg),
            "steel_kg": round(steel_kg)}

rc_beam(8.0, 300, 600)   # -> volume 1.44 m3, ~3456 kg concrete, ~169 kg steel
```

How much *detail* an object carries is its **Level of Development (LOD)** -
an AIA scale that separates geometry richness from information:

- **LOD 100** - conceptual; a symbol or massing, no real dimensions.
- **LOD 200** - approximate size, shape and location; generic.
- **LOD 300** - precise geometry, specific dimensions and orientation.
- **LOD 350** - LOD 300 plus interfaces/connections to other elements.
- **LOD 400** - fabrication and assembly detail, ready for shop drawings.
- **LOD 500** - as-built, verified for operation.

A related idea, **Level of Information Need** (ISO 19650), reminds you to
model only to the detail the *purpose* requires - over-modeling wastes
effort.

```mermaid
graph LR
    PARAM["Parameters and rules"] --> FAM["Family or type"]
    FAM --> INST["Instances in the model"]
    INST --> LOD["Level of development"]
    LOD --> USE["Fit the modeling to the purpose"]
```

Remember: parameters make objects smart and editable; LOD tells everyone
how much to trust the geometry and data at each stage.

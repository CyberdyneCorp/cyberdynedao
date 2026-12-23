# Minerals and rocks

A **mineral** is a naturally occurring solid with a definite chemical
composition and an ordered crystal structure - quartz, feldspar, mica,
calcite. A **rock** is an aggregate of one or more minerals. What the
minerals are, and how they are bound together, controls how strong,
durable and watertight the rock is for engineering.

Rocks are grouped into **three families** by how they form:

- **Igneous** - crystallized from molten magma or lava. **Intrusive**
  rocks (granite) cool slowly underground into coarse, interlocking
  crystals and are typically strong and durable. **Extrusive** rocks
  (basalt) cool fast at the surface into fine grains.
- **Sedimentary** - formed by deposition and **cementation** of
  weathered fragments or chemical precipitates: sandstone, shale,
  limestone. They occur in **beds** (layers) and their strength varies
  widely with the cement and porosity.
- **Metamorphic** - existing rock transformed by heat and pressure
  without melting: shale becomes slate, limestone becomes marble,
  granite becomes gneiss. Many develop **foliation** - a planar fabric
  that is a plane of weakness.

For engineering, a key strength measure is the **Unconfined Compressive
Strength (UCS)**. A rough field-to-lab classification:

```text
Rock strength by UCS (approx., after ISRM):
  Very weak      1 - 5 MPa     crumbles, weak shale
  Weak           5 - 25 MPa    weathered sandstone
  Medium strong  25 - 50 MPa   many limestones
  Strong         50 - 100 MPa  sound sandstone, marble
  Very strong    100 - 250 MPa fresh granite, basalt
```

A fresh granite at 150 MPa makes an excellent foundation rock; a weak,
laminated shale at 3 MPa may soften in water and needs great care.

```mermaid
graph TD
    MAGMA["Molten magma"] --> IGN["Igneous rock"]
    IGN --> WEATH["Weathering and erosion"]
    WEATH --> SED["Sedimentary rock"]
    SED --> HEATP["Heat and pressure"]
    IGN --> HEATP
    HEATP --> MET["Metamorphic rock"]
    MET --> MELT["Melting"]
    MELT --> MAGMA
```

Remember: identify the rock family and its minerals first - it predicts
strength, durability, and where the weaknesses will be.

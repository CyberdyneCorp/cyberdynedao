# BIM for infrastructure (CIM) and digital handover

Civil infrastructure is mostly **linear** - roads, rail, tunnels, pipelines
- and modeled along an **alignment** (a horizontal and vertical route with
chainage/stationing) rather than around floors. This infrastructure-focused
practice is often called **CIM (Civil Information Modeling)**. It ties the
model to **terrain and geospatial context** (surveys, GIS, a coordinate
reference system), so a bridge sits correctly on real ground.

Key CIM ideas:

- **Alignment and corridor** - the road/rail is a template swept along the
  alignment; earthworks and pavement layers are generated from it.
- **Georeferencing** - the model is placed in a real coordinate system
  (for example UTM/SIRGAS 2000), essential when it meets survey and GIS.
- **IFC 4.3** - the IFC schema was extended for infrastructure with entities
  like **IfcAlignment**, **IfcRoad**, **IfcBridge**, **IfcRail** - so
  openBIM now covers civil assets, not just buildings.

Modern civil delivery increasingly feeds a **digital twin**: the as-built
model connected to live IoT sensor data (strain, settlement, traffic) for
operation - the 6D end of the lifecycle.

The final deliverable is a **digital handover**: not a stack of paper, but
the **as-built model plus structured asset data** for the operator. A
common format is **COBie**, which delivers asset information (equipment,
spaces, warranties, maintenance) as a structured dataset:

```text
COBie handover extract - drainage asset
  Component   : Pump-Station-PS1
  Space       : Chamber-CH-04
  Type        : Submersible pump 15 kW
  Serial      : SN-88213
  WarrantyEnd : 2031-05-08
  Maintenance : Inspect impeller every 6 months
```

```mermaid
graph LR
    ALIGN["Alignment and terrain"] --> CORR["Corridor model CIM"]
    CORR --> IFC43["IFC 4.3 infrastructure"]
    IFC43 --> ASBUILT["As built model"]
    ASBUILT --> COBIE["COBie asset data"]
    ASBUILT --> TWIN["Digital twin with IoT"]
    COBIE --> OPS["Operate and maintain"]
    TWIN --> OPS
```

Remember: infrastructure BIM models along an alignment on real terrain,
IFC 4.3 makes it openBIM, and the project ends not with drawings but with a
digital handover - an as-built model and structured asset data that feed
operation and a digital twin.

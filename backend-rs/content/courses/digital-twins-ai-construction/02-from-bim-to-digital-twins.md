# From BIM to digital twins

**BIM (Building Information Modeling)** is a rich 3D model where every
element - a beam, a wall, a valve - carries data: material, dimensions,
cost, install date. It is the coordinated source of truth for *design and
construction*, exchanged through the open **IFC** format and governed by
**ISO 19650**.

A **digital twin** goes one step further. It is a BIM (or other) model
**connected to the real asset by a live data feed**, so the model
reflects the asset's actual current state, not just its designed state.
The formal definition (ISO 23247) has three parts you should keep
straight:

- **Physical asset** - the real bridge, building, or plant.
- **Virtual model** - the digital representation of it.
- **The connection** - a two-way data link. Sensor data flows *up* into
  the model; analysis and control can flow *down* to the asset.

The connection is what separates a twin from a plain 3D model. A common
way to describe maturity is a **ladder**:

- **Descriptive** - the twin shows what the asset *is* now (geometry plus
  live readings).
- **Diagnostic** - it helps explain *why* something is happening.
- **Predictive** - it forecasts what *will* happen (later lessons).
- **Prescriptive** - it recommends what to *do*.

```mermaid
graph LR
    BIM["BIM model IFC and ISO 19650"] --> TWIN["Digital twin"]
    PHYS["Physical asset"] -->|"sensor data up"| TWIN
    TWIN -->|"control and insight down"| PHYS
    TWIN --> DESC["Descriptive state now"]
    DESC --> DIAG["Diagnostic why"]
    DIAG --> PRED["Predictive what next"]
    PRED --> PRESC["Prescriptive what to do"]
```

A minimal state-sync record - the kind of message that keeps a twin in
step with its asset - looks like this:

```python
# One reading updating an element in the twin
reading = {
    "element_id": "BRG-PIER-03",     # matches the IFC GUID in the model
    "metric": "tilt_deg",
    "value": 0.42,
    "timestamp": "2026-07-11T09:15:00Z",
    "sensor_id": "INCL-114",
}
# The twin stores this against the element and flags if it drifts
# past a design threshold (here 0.5 deg of pier tilt).
alert = reading["value"] > 0.5
```

Remember: BIM describes the *designed* asset; a digital twin stays
synchronized with the *real* one through a live connection - and that
connection is the whole point.

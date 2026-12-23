# Digital twins of processes

A **digital twin** is a simulation model that runs **alongside the real
plant**, continuously fed with **live sensor data**, so it mirrors the
actual operating state in real time. A design simulation is a model of a
plant that might exist; a digital twin is a model of the plant that *does*
exist, kept in step with it.

What makes a twin more than a simulation:

- **Live data link** - plant historians and sensors (via OPC UA, MQTT, or
  a historian like OSIsoft PI) stream measured flows, temperatures and
  pressures into the model continuously.
- **Data reconciliation** - measurements always carry error, so the twin
  reconciles them against the mass and energy balances to produce one
  consistent, corrected picture of the plant.
- **Feedback and use** - the reconciled model then supports monitoring,
  what-if studies, soft sensors (estimating things you cannot measure),
  predictive maintenance and optimization.

The three levels are worth keeping straight:

```text
Digital MODEL   - a static simulation; no automatic data exchange.
Digital SHADOW  - real plant data flows INTO the model (one direction).
Digital TWIN    - two-way: data flows in, and model-driven decisions
                  (setpoints, advice, optimization) flow back to the plant.
The two-way feedback loop is what makes it a true twin.
```

Digital twins are a pillar of **Industry 4.0**, and increasingly they
couple a first-principles simulator with **machine-learning models**
trained on operating history - hybrid models for property prediction,
optimization and anomaly detection that a rigorous model alone would be
too slow to provide online.

```mermaid
graph TD
    PLANT["Real plant sensors"] --> DATA["Live data historian"]
    DATA --> RECON["Data reconciliation"]
    RECON --> TWIN["Digital twin model"]
    TWIN --> INSIGHT["Monitoring and soft sensors"]
    TWIN --> OPT["Optimization and what-if"]
    OPT --> SETPT["Improved setpoints"]
    SETPT --> PLANT
```

Use cases in practice: catching equipment drift before it fails
(predictive maintenance), estimating an unmeasured composition from
temperatures and pressures (a soft sensor), and continuously nudging
setpoints toward the most profitable operating point (real-time
optimization).

Remember: a digital twin is a live, data-fed, two-way model of an existing
plant - reconciled against real measurements and closing the loop back to
operations, often with machine learning alongside the physics.

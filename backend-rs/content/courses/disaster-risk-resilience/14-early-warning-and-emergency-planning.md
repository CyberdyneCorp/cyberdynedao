# Early warning and emergency planning

A hazard forecast only saves lives if it reaches the right people in time
to act. A **people-centred early warning system (EWS)** has **four
linked elements** - and it is only as strong as its weakest link:

1. **Risk knowledge** - who and what is exposed, and where.
2. **Monitoring and forecasting** - sensors, radar, and models that detect
   the hazard building (rain gauges, river levels, tailings pore-pressure,
   satellite hotspots).
3. **Warning dissemination** - getting an actionable message to people
   (sirens, SMS/cell broadcast, radio) with clear instructions.
4. **Response capability** - people who *know what to do* and can do it -
   rehearsed evacuation routes, shelters, drills.

A famous failure mode: a perfect forecast that never reaches households,
or reaches them with no rehearsed action, saves no one. In Brazil,
**CEMADEN** monitors and forecasts, while **Defesa Civil** issues alerts
and runs the local response.

Warnings need a **lead time** longer than the time people need to reach
safety:

```text
Effective warning condition
  Lead time  >=  Detection delay + Dissemination delay + Response time

  Example (debris flow):
    Forecast issued 40 min before impact           lead time = 40 min
    Detection + processing                          = 5 min
    Alert dissemination (siren + SMS)               = 5 min
    Households evacuate to high ground              = 25 min
    Slack = 40 - (5 + 5 + 25) = 5 min  ->  people reach safety in time
```

Planning turns this into documents and muscle memory: a **contingency
plan** per hazard, mapped **evacuation routes** and shelters, defined
**alert levels** (observation -> attention -> alert -> maximum), and
regular **community drills**. The **Sendai Framework's** Target G is
explicitly to expand multi-hazard early warning coverage.

```mermaid
graph LR
    KNOW["Risk knowledge"] --> MON["Monitoring and forecast"]
    MON --> DISS["Warning dissemination"]
    DISS --> RESP["Response capability"]
    RESP --> SAFE["People reach safety"]
    DRILL["Community drills"] --> RESP
```

Remember: an early warning system is a chain of four links - risk
knowledge, monitoring, dissemination, and rehearsed response - and it
fails at its weakest link, which is usually the last-mile human one.

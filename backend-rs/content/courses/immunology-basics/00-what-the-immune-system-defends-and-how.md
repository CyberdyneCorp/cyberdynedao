
# What the immune system defends and how

The **immune system** is the body's defence against pathogens — viruses,
bacteria, fungi, parasites — and against transformed (cancer) cells. Its central
problem is **discrimination**: destroy what is dangerous while sparing healthy
self tissue.

Defence is **layered**. The first layer is **anatomical and chemical barriers**
(skin, mucus, low stomach pH, lysozyme). If breached, **innate immunity** reacts
within minutes to hours: it is fast, germline-encoded and the same on every
exposure. If the threat persists, **adaptive immunity** mounts a slower (days),
highly specific response that improves with experience and leaves **memory**.

```mermaid
flowchart LR
  PATH["Pathogen"] --> BAR["Barriers: skin, mucus, pH, lysozyme"]
  BAR --> INN["Innate: minutes-hours, fixed specificity"]
  INN --> ADA["Adaptive: days, clonal, memory"]
  ADA --> MEM["Immunological memory"]
```

The two arms differ in **kinetics**. A primary innate response rises and falls
quickly; the adaptive response lags but climbs higher, and on re-exposure memory
makes it faster and larger. The growth of a responding lymphocyte clone is
roughly exponential during expansion:

```plot
{"title": "Clonal expansion during a response", "xLabel": "days", "yLabel": "relative cell number", "xRange": [0, 10], "yRange": [0, 20], "grid": true, "functions": [{"expr": "exp(0.3*x)", "label": "expanding clone", "color": "#2563eb"}]}
```

**Next:** the barriers and innate cells that meet a pathogen first.


# Sterilisation and disinfection kinetics

Controlling microbes means removing or killing them. **Sterilisation** destroys
all life (including spores); **disinfection** reduces vegetative pathogens on
surfaces; **antisepsis** does so on living tissue. Methods are physical (heat,
filtration, radiation) or chemical (alcohols, aldehydes, oxidisers).

Killing by heat or chemical follows **first-order (exponential) kinetics**: a
constant fraction of survivors dies per unit time, so the survivor count falls
exponentially, $N = N_0 e^{-kt}$.

```plot
{"title": "Exponential microbial kill curve", "xLabel": "exposure time (relative)", "yLabel": "surviving fraction", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "N/N0 = e^(-kt)", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  HEAT["Moist heat (autoclave 121C)"] --> KILL["Denature proteins / nucleic acids"]
  CHEM["Chemical agent"] --> KILL
  KILL --> LOG["Log-linear survivor decline"]
  LOG --> DVAL["Defined by D and z values"]
```

Two parameters quantify resistance: the **decimal reduction time D** is the time
to kill 90% (one log) of the population at a given temperature; the **z value**
is the temperature rise needed to cut D tenfold. The **autoclave** (saturated
steam at 121 C, 15 psi, ~15 min) is the workhorse, achieving a wide safety
margin (the 12-D concept for spore-formers). Filtration (0.22 um membranes)
sterilises heat-sensitive fluids without killing.

**Next:** test the quantitative core.

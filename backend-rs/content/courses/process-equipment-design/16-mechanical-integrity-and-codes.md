# Mechanical integrity and codes

Individual equipment is designed to individual codes, but they sit inside
one framework: a plant must demonstrate **mechanical integrity** - that
its pressure-containing equipment is designed, built, inspected and
maintained so it does not fail. This lesson ties the codes together and
adds the parts that protect equipment beyond its own walls.

The **map of codes** you have met and their neighbours:

```text
Equipment                Governing standard(s)
-----------------------  ------------------------------------------
Pressure vessels         ASME BPVC Section VIII (Div 1/2)
Reactors (as vessels)    ASME BPVC Section VIII + relief sizing
Heat exchangers          ASME VIII (pressure parts) + TEMA (mechanical)
Distillation columns     ASME VIII (the shell is a pressure vessel)
Atmospheric tanks        API 650   (low pressure: API 620)
Tank venting             API 2000
Process piping           ASME B31.3
Flanges and fittings     ASME B16.5 / B16.47
Relief devices           ASME VIII UG-125+; sizing API 520/521
Materials and welding    ASME II (materials) and IX (welding qualification)
In-service inspection    API 510 (vessels), 570 (piping), 653 (tanks)
```

Three integrity ideas cut across all of them:

- **Overpressure protection.** Every pressure system needs a **relief
  device** - a relief valve or rupture disc - sized (API 520/521) for the
  worst credible case: blocked outlet, fire exposure, thermal expansion,
  or reaction runaway. The relief is the last line of defence when
  controls fail.
- **Inspection and testing.** New equipment is proof-tested, usually by a
  **hydrotest** to about **1.3 times** the design pressure (ASME VIII), and
  welds are examined. In service, equipment is re-inspected on a schedule
  (the API 5xx codes) - often **risk-based inspection (RBI)** that
  concentrates effort where failure is most likely and most consequential.
- **Management of change.** Any change to equipment, materials or operating
  conditions must be re-evaluated against the codes before it is made -
  quietly running a vessel hotter or at higher pressure than its stamp
  allows is how integrity is lost.

```mermaid
graph TD
    DESIGN["Design to the governing code"] --> BUILD["Fabricate and weld to ASME IX"]
    BUILD --> TEST["Hydrotest about 1.3 times design pressure"]
    TEST --> RELIEF["Relief device sized for worst case"]
    RELIEF --> OPERATE["Operate within the stamped limits"]
    OPERATE --> INSPECT["In service inspection API 510 570 653"]
    INSPECT --> MOC["Management of change re-evaluates"]
    MOC --> OPERATE
```

Remember: sizing gets you the right equipment; mechanical integrity -
relief protection, proof and in-service inspection, and disciplined change
control - keeps it safe for the whole life of the plant.

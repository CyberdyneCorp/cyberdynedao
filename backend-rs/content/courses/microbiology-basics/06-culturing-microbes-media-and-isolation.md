
# Culturing microbes: media and isolation

To study a microbe we usually grow a **pure culture** — a population descended
from one cell. **Culture media** supply carbon, nitrogen, energy and trace
nutrients. Media are classified by purpose:

- **Defined (synthetic)**: exact chemical composition, known concentrations.
- **Complex**: rich extracts (peptone, yeast extract) of unknown exact makeup.
- **Selective**: inhibit unwanted organisms (e.g. MacConkey with bile salts).
- **Differential**: reveal traits by colour (e.g. blood agar haemolysis).

```mermaid
flowchart LR
  SAMP["Mixed sample"] --> STREAK["Streak-plate dilution"]
  STREAK --> COL["Isolated colonies"]
  COL --> PICK["Pick single colony"]
  PICK --> PURE["Pure culture"]
```

The classic isolation method is the **streak plate**, which dilutes cells across
agar until individual cells are far enough apart to grow into discrete
**colonies** — each a clone of one founding cell (a CFU, colony-forming unit).
Robert Koch's solidification of media with **agar** made this routine.

Not every microbe grows on plates: the **great plate-count anomaly** notes that
microscopic counts vastly exceed culturable counts, because most environmental
microbes are not yet cultivable. The fraction recovered on standard media stays
low even as sampling effort rises:

```plot
{"title": "Culturable fraction vs sampling effort", "xLabel": "sampling effort (relative)", "yLabel": "fraction recovered on plates", "xRange": [0, 10], "yRange": [0, 0.1], "grid": true, "functions": [{"expr": "0.09*x/(2+x)", "label": "saturating recovery (~1%)", "color": "#dc2626"}]}
```

**Next:** how a population grows over time.


# Soft ionization: ESI and MALDI

Early ionization methods shattered fragile biomolecules. The 2002 Nobel Prize
recognized two **soft ionization** techniques that transfer large, intact
molecules into gas-phase ions: **electrospray ionization (ESI)** and
**matrix-assisted laser desorption/ionization (MALDI)**.

```mermaid
flowchart TB
  subgraph ESI
    L["Liquid (LC eluent)"] --> N["Charged droplets"]
    N --> M["Solvent evaporation -> multiply-charged ions"]
  end
  subgraph MALDI
    C["Analyte in matrix crystal"] --> P["UV laser pulse"]
    P --> S["Desorbed singly-charged ions"]
  end
```

In **ESI**, the sample flows through a needle held at high voltage; the liquid
forms a Taylor cone and sprays charged droplets that shrink by evaporation until
ions desorb. ESI produces **multiply-charged** ions, pairs naturally with liquid
chromatography, and is the standard for bottom-up proteomics. In **MALDI**, the
analyte is co-crystallized with a UV-absorbing matrix and hit by a laser pulse;
it yields mostly **singly-charged** ions, tolerates salts and is fast — ideal for
MALDI-TOF imaging and microbial identification.

The ESI signal grows with concentration up to a saturation point where the
droplet surface charge is the limit:

```plot
{"title": "ESI response vs analyte concentration", "xLabel": "relative concentration", "yLabel": "ion signal", "xRange": [0,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "saturating response", "color": "#16a34a"}]}
```

**Next:** coupling separation to MS with LC-MS.

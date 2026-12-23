# IC fabrication & the CMOS process flow

A chip is built **layer by layer** on a silicon wafer, repeating a small set of
unit steps dozens to hundreds of times. Understanding the steps demystifies why a
transistor looks and behaves the way it does.

## The unit steps

| Step | What it does | How |
|------|--------------|-----|
| **Oxidation** | grow insulating SiO2 | heat the wafer in oxygen/steam |
| **Photolithography** | print a pattern | coat photoresist, expose through a **mask**, develop |
| **Etch** | remove material in the pattern | plasma (dry) or chemical (wet) etch |
| **Ion implantation** | dope selectively | fire dopant ions, then **anneal** to activate |
| **Deposition** | add a film (metal, oxide, poly) | CVD, PVD/sputtering, ALD |
| **CMP** | flatten the surface | chemical-mechanical polish |

Lithography is the **pattern-defining** step and the one that sets the node: the
smallest feature is limited by the exposure wavelength and optics. The industry
moved from deep-UV (193 nm, with multi-patterning tricks) to **EUV (13.5 nm)** to
keep printing ever-smaller features.

```mermaid
flowchart LR
  OXIDE["grow oxide"] --> RESIST["coat photoresist"]
  RESIST --> EXPOSE["expose through mask (litho)"]
  EXPOSE --> DEV["develop"]
  DEV --> ETCH["etch"]
  ETCH --> IMPLANT["implant + anneal"]
  IMPLANT --> STRIP["strip resist"]
  STRIP --> REPEAT["repeat for next layer"]
```

## Ion implantation -- doping by the numbers

Dopants are ionised, accelerated to keV-MeV energies, and slammed into the wafer.
Energy sets the **depth**, dose sets the **concentration**. The implant lands in a
roughly Gaussian profile about a projected range $R_p$; a thermal **anneal** then
repairs lattice damage and activates the dopants. Slide the implant energy (range)
and watch the doping profile move deeper:

```plot
{"title": "Implant doping profile (Gaussian); slide implant energy / range", "xLabel": "depth into wafer (relative)", "yLabel": "dopant concentration (normalized)", "xRange": [0, 4], "yRange": [0, 1.05], "grid": true, "controls": [{"name": "Rp", "range": [0.3, 3], "value": 1, "label": "projected range Rp (energy)"}], "functions": [{"expr": "exp(-(x-Rp)*(x-Rp)/0.3)", "label": "N(x) ~ exp(-(x-Rp)^2/2dRp^2)"}]}
```

## Thermal oxidation -- the Deal-Grove growth

Oxide grows fast at first (reaction-limited) then slows (diffusion-limited, as
oxygen must cross the existing oxide). The thickness follows a square-root-like law
in time -- a classic Deal-Grove curve:

```plot
{"title": "Thermal oxide growth: thin film linear, thick film sqrt(time)", "xLabel": "oxidation time (relative)", "yLabel": "oxide thickness (relative)", "xRange": [0, 10], "yRange": [0, 4], "grid": true, "functions": [{"expr": "sqrt(1 + 1.5*x) - 1", "label": "thickness ~ Deal-Grove"}]}
```

## The CMOS flow in one breath

Define wells (n-well, p-well) -> grow gate oxide -> deposit and pattern the
**polysilicon (or metal) gate** -> implant lightly-doped source/drain extensions ->
spacers -> heavy source/drain implant + anneal -> silicide the contacts -> then
**back-end-of-line**: many layers of oxide and metal interconnect, separated by
vias, tied together by CMP. A modern chip has 10-20 metal layers above the
transistors.

## Real-world hook

This is a multi-hundred-billion-dollar global industry: **fabs** costing tens of
billions, **EUV scanners** (ASML) costing hundreds of millions each, and a supply
chain whose disruption stalls cars and electronics worldwide. **Yield** -- the
fraction of working dies -- is the economic heartbeat of the whole business.

```matlab
q = 1.602e-19; dose = 1e13; depth = 100e-7;   % atoms/cm^2, cm
peak_conc = dose/depth;                        % rough peak doping (cm^-3)
```

```python
q, dose, depth = 1.602e-19, 1e13, 100e-7      # atoms/cm^2, cm
peak_conc = dose/depth                         # rough peak doping (cm^-3)
```

**Next:** turning these devices into equations a simulator can use -- SPICE models.

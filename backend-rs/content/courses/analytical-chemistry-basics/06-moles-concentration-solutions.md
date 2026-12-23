
# Moles, concentration & solutions

Quantitative chemistry counts particles in **moles**: one mole is Avogadro's
number $N_A = 6.022\times10^{23}$ entities. The amount $n$ relates to mass $m$
through the molar mass $M$:

$$n = \frac{m}{M}.$$

The workhorse concentration unit is **molarity**, $c = n/V$ (mol/L). Trace work
uses mass concentration (mg/L $\approx$ ppm in water) or molality (mol per kg
solvent, temperature-independent). **Dilution** conserves moles, so the master
relation is

$$c_1 V_1 = c_2 V_2.$$

This linear law means a fixed dilution factor scales concentration
proportionally — useful when an unknown reads off the top of a calibration
range:

```plot
{"title": "Serial dilution: concentration vs added solvent", "xLabel": "dilution factor", "yLabel": "concentration (relative)", "xRange": [1, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/x", "label": "c = c0 / DF", "color": "#16a34a"}]}
```

Preparing a standard well is half of analytical accuracy: weigh a primary
standard to constant mass, dissolve quantitatively, and dilute to the mark in a
volumetric flask at a controlled temperature.

```mermaid
flowchart LR
  S["Weigh primary standard"] --> D["Dissolve fully"]
  D --> V["Dilute to mark (volumetric flask)"]
  V --> ST["Stock solution c1"]
  ST --> W["Working standards by c1 V1 = c2 V2"]
```

**Next:** equilibrium — acids, bases and buffers.

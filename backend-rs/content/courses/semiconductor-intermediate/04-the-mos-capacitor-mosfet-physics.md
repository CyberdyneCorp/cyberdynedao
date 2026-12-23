# The MOS capacitor & MOSFET physics

The **MOSFET** is the most-manufactured object in history. Its heart is the **MOS
capacitor**: metal (gate) / oxide (insulator) / semiconductor (body). Understand
the capacitor and the transistor falls out.

## The MOS capacitor: three regimes

Apply a gate voltage to a MOS capacitor over p-type silicon and the surface passes
through three states:

| Gate voltage | Surface state | What is there |
|--------------|---------------|---------------|
| Negative | **accumulation** | holes pile up at the surface |
| Small positive | **depletion** | surface swept clean, a depletion layer grows |
| Large positive ($> V_{th}$) | **inversion** | electrons gather -- an n-type channel forms |

The gate voltage at which the surface **inverts** (becomes n-type at a p body) is
the **threshold voltage** $V_{th}$. Above it, a conductive **channel** of
electrons connects source to drain.

```mermaid
stateDiagram-v2
  [*] --> Accumulation
  Accumulation --> Depletion: Vg rises past 0
  Depletion --> Inversion: Vg > Vth (channel forms)
  Inversion --> Depletion: Vg < Vth
```

## The MOSFET I-V

With a channel formed, the drain voltage $V_{DS}$ pushes current through it. Two
regions:

- **Triode / linear** ($V_{DS} < V_{GS} - V_{th}$): the channel acts like a
  voltage-controlled resistor.
  $$I_D = k\left[(V_{GS}-V_{th})V_{DS} - \tfrac{1}{2}V_{DS}^2\right].$$
- **Saturation** ($V_{DS} \ge V_{GS} - V_{th}$): the channel **pinches off** at the
  drain; current saturates and depends (to first order) only on the gate:
  $$I_D = \tfrac{1}{2}k\,(V_{GS}-V_{th})^2, \qquad k = \mu C_{ox}\frac{W}{L}.$$

That square-law saturation current is the amplifier's workhorse. Slide $V_{GS}$ to
move between the family of curves; note the parabolic onset then the flat plateau:

```plot
{"title": "MOSFET output characteristic Id vs Vds (slide Vgs), Vth=1", "xLabel": "Vds (V)", "yLabel": "Id (mA)", "xRange": [0, 5], "yRange": [0, 12], "grid": true, "controls": [{"name": "Vgs", "range": [1, 4], "value": 3, "label": "gate voltage Vgs (V)"}], "functions": [{"expr": "(Vgs>1)*((x < (Vgs-1))*2*((Vgs-1)*x - 0.5*x*x) + (x >= (Vgs-1))*(Vgs-1)*(Vgs-1))", "label": "Id (triode then saturation)"}]}
```

And the transfer curve -- the square-law turn-on above threshold (slide $V_{th}$):

```plot
{"title": "MOSFET transfer: Id = 0.5 k (Vgs - Vth)^2 in saturation (slide Vth)", "xLabel": "Vgs (V)", "yLabel": "Id (mA)", "xRange": [0, 5], "yRange": [0, 18], "grid": true, "controls": [{"name": "Vth", "range": [0.5, 3], "value": 1, "label": "threshold Vth (V)"}], "functions": [{"expr": "(x>Vth)*2*(x-Vth)*(x-Vth)", "label": "Id (saturation)"}]}
```

## What sets the threshold

$V_{th}$ depends on the gate-body work-function difference, the oxide thickness and
charge, the body doping, and the **body bias** (the body effect: reverse-biasing
the body raises $V_{th}$). Setting $V_{th}$ precisely is a central goal of the
fabrication process (Advanced course).

## Real-world hook

MOSFETs are **everything digital** (CMOS logic = complementary n- and p-MOS),
**power switching** (a power MOSFET's on-resistance $R_{DS(on)}$ sets supply
efficiency), and **analog** (the square law gives gain). The same device, scaled,
is in a wristwatch and a data-center GPU.

```matlab
k = 1e-3; Vth = 1; Vgs = 3;     % device params
Id_sat = 0.5*k*(Vgs - Vth)^2;   % saturation current (A)
```

```python
k, Vth, Vgs = 1e-3, 1, 3
Id_sat = 0.5*k*(Vgs - Vth)**2   # saturation current
```

**Next:** what limits how fast these devices run -- capacitances.

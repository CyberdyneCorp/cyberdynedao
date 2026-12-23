# BJT physics: injection & current gain

A **bipolar junction transistor** is two PN junctions sharing a thin middle
layer: **emitter-base-collector** (NPN or PNP). Its genius is **minority-carrier
injection** across a base thin enough that carriers cross it before recombining.

## How it works (NPN, active region)

1. The **base-emitter** junction is **forward** biased: the heavily-doped emitter
   injects a flood of electrons into the thin, lightly-doped base.
2. The **base-collector** junction is **reverse** biased.
3. Because the base is **thin** (much less than a diffusion length), almost all
   injected electrons diffuse across and are swept into the collector before they
   can recombine. Only a tiny fraction recombines, supplied by the base current.

So a **small base current controls a large collector current**:

$$I_C = \beta\,I_B, \qquad I_E = I_C + I_B = (\beta + 1)\,I_B,$$

with current gain $\beta$ (or $h_{FE}$) typically 50-300. The collector current
also follows an exponential in $V_{BE}$ (it is a forward-biased junction):

$$I_C = I_S\,e^{V_{BE}/V_T}.$$

```mermaid
flowchart LR
  E["emitter (n+) : injects electrons"] --> B["base (p, thin)"]
  B --> C["collector (n) : collects them"]
  IB["small base current"] --> B
```

## The output characteristic and the Early effect

Sweep $V_{CE}$ at fixed $I_B$ and $I_C$ stays nearly flat (a current source) once
past **saturation** (~0.2 V). The gentle upward slope is the **Early effect**: more
$V_{CE}$ widens the base-collector depletion, thinning the effective base, nudging
$I_C$ up. Slide the base drive and watch the family of curves shift:

```plot
{"title": "BJT output characteristic Ic vs Vce (slide base current)", "xLabel": "Vce (V)", "yLabel": "Ic (mA)", "xRange": [0, 10], "yRange": [0, 12], "grid": true, "controls": [{"name": "Ib", "range": [10, 80], "value": 40, "label": "base current Ib (uA)"}], "functions": [{"expr": "(x>0.2)*0.1*Ib*(1 + x/80)", "label": "Ic = beta*Ib*(1 + Vce/Va)"}]}
```

## Gummel and the limits of beta

Gain is not free: $\beta$ falls at very low and very high currents, varies with
temperature, and spreads enormously part-to-part. Good circuits never rely on a
specific $\beta$ -- they use feedback (the Electronics track's biasing lesson).

## Real-world hook

BJTs dominate where you want **low noise and high transconductance**: audio and RF
amplifiers, precision references (the **bandgap reference** exploits the
predictable $V_{BE}$ temperature drift), high-speed logic (ECL), and as the output
stage of many op-amps. Power BJTs and **Darlington pairs** switch motors and lamps.

```matlab
beta = 150; Ib = 40e-6;
Ic = beta*Ib;                   % 6 mA collector current
Ie = (beta+1)*Ib;               % emitter current
```

```python
beta, Ib = 150, 40e-6
Ic = beta*Ib                    # 6 mA collector current
Ie = (beta+1)*Ib                # emitter current
```

**Next:** the device in every chip -- the MOSFET.

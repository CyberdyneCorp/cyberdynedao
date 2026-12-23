# The MOSFET as an analog device

Digital design treats a MOSFET as an on/off switch. **Analog** design lives in
the in-between, where the transistor is a **voltage-controlled current source**.
Master three quantities and you can read any analog datasheet.

## The three regions of operation

| Region | Condition | Drain current $I_D$ |
|--------|-----------|---------------------|
| Cut-off | $V_{GS} < V_{th}$ | ~0 |
| Triode (linear) | $V_{GS} > V_{th}$, $V_{DS} < V_{ov}$ | $\mu C_{ox}\frac{W}{L}\left[(V_{GS}-V_{th})V_{DS} - \frac{V_{DS}^2}{2}\right]$ |
| Saturation (active) | $V_{GS} > V_{th}$, $V_{DS} \ge V_{ov}$ | $\frac{1}{2}\mu C_{ox}\frac{W}{L}(V_{GS}-V_{th})^2(1 + \lambda V_{DS})$ |

The **overdrive** $V_{ov} = V_{GS} - V_{th}$ is the analog designer's main knob.
Analog amplifiers nearly always bias the device in **saturation**, where $I_D$
depends strongly on $V_{GS}$ and weakly on $V_{DS}$ - exactly a current source
you steer with the gate. The square-law curve (slide the threshold):

```plot
{"title": "NMOS saturation: Id = 0.5 k (Vgs - Vth)^2 (slide Vth)", "xLabel": "Vgs (V)", "yLabel": "Id (mA)", "xRange": [0, 3], "yRange": [0, 10], "grid": true, "controls": [{"name": "Vth", "range": [0.3, 1.2], "value": 0.6, "label": "threshold Vth (V)"}], "functions": [{"expr": "(x>Vth)*2*(x-Vth)^2", "label": "Id (saturation)"}]}
```

## Transconductance gm: the gain engine

**Transconductance** $g_m$ is how much drain current wiggles per gate-voltage
wiggle - the slope of that curve:

$$g_m = \frac{\partial I_D}{\partial V_{GS}} = \mu C_{ox}\frac{W}{L}(V_{GS}-V_{th}) = \frac{2 I_D}{V_{ov}} = \sqrt{2\mu C_{ox}\tfrac{W}{L} I_D}.$$

Those three forms say the same thing differently: for a given current, a
**smaller overdrive gives more $g_m$** (good for gain, bad for headroom and
matching). This single tradeoff drives a huge fraction of analog design choices.

## Output resistance ro: the leak

In an ideal current source $I_D$ would not depend on $V_{DS}$ at all. The real
device has **channel-length modulation**: $I_D$ creeps up with $V_{DS}$, modeled
by a finite output resistance

$$r_o = \frac{1}{\lambda I_D}.$$

A higher $r_o$ is a more ideal current source - and, as the next lesson shows, a
higher amplifier gain.

## The small-signal model

For small wiggles around the bias point, replace the transistor with a linear
model: a current source $g_m v_{gs}$ in parallel with $r_o$ (and gate-source/
gate-drain capacitances for the frequency lesson). This linearization is what
makes hand analysis of amplifiers possible.

```mermaid
flowchart LR
  G["gate (vgs)"] --> GM["current source gm*vgs"]
  GM --> D["drain"]
  RO["ro in parallel"] --> D
  S["source"] --> GM
```

## Same calculation, two languages

```spice
* NMOS in saturation - DC operating point and gm
M1 d g 0 0 nmos W=10u L=0.5u
Vgs g 0 0.9
Vds d 0 1.2
.model nmos NMOS (VTO=0.6 KP=120u LAMBDA=0.1)
.op
```

```python
mu_cox_w_l = 120e-6 * (10 / 0.5)   # KP * W/L
vth, vgs, vds = 0.6, 0.9, 1.2
lam = 0.1
vov = vgs - vth                     # overdrive 0.3 V
Id = 0.5 * mu_cox_w_l * vov**2 * (1 + lam * vds)
gm = mu_cox_w_l * vov               # 2*Id/vov
ro = 1 / (lam * Id)
print(Id, gm, ro)
```

**Real-world:** every op-amp, RF low-noise amplifier, ADC comparator, and image
sensor pixel is built from MOSFETs biased exactly like this. The intrinsic gain
$g_m r_o$ of one transistor is the currency of analog IC design.

**Next:** wire one transistor into the three single-stage amplifiers.

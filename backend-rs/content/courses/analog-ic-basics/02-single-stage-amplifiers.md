# Single-stage amplifiers

One transistor plus a load makes an amplifier. Which terminal you drive and which
you tap gives three canonical stages, each with a personality.

## Common-source: the voltage gain workhorse

Drive the **gate**, take the output at the **drain**. The small-signal gain is

$$A_v = -g_m (r_o \parallel R_D) \xrightarrow{R_D \to \infty} -g_m r_o.$$

That $g_m r_o$ is the **intrinsic gain** - the most voltage gain one transistor
can give. It inverts (the minus sign) and has high output resistance. Slide the
load resistance and watch the gain build toward the intrinsic limit:

```plot
{"title": "Common-source gain magnitude = gm*(ro||Rd), gm=2m ro=50k (slide Rd)", "xLabel": "drain load Rd (kohm)", "yLabel": "|Av| (V/V)", "xRange": [1, 200], "yRange": [0, 110], "grid": true, "controls": [{"name": "gm", "range": [1, 4], "value": 2, "label": "gm (mA/V)"}], "functions": [{"expr": "gm*(50*x/(50+x))", "label": "|Av|"}]}
```

## Common-gate: the current buffer

Drive the **source**, take the output at the **drain**, gate held fixed. It has
**low input resistance** ($1/g_m$) and high output resistance - a current buffer.
It is the top half of a **cascode** and the input of many RF amplifiers because
it has no Miller capacitance to limit bandwidth.

## Common-drain (source follower): the voltage buffer

Drive the **gate**, take the output at the **source**. Gain is just **below 1**:

$$A_v = \frac{g_m R_S}{1 + g_m R_S} \approx 1.$$

It does not amplify voltage - it amplifies **current/drive**, presenting high
input resistance and low output resistance ($\approx 1/g_m$). Use it to drive a
heavy load or a long line without loading the previous high-impedance stage.

```mermaid
flowchart LR
  CS["Common-source: gate in, drain out -- high gain, inverting"]
  CG["Common-gate: source in, drain out -- current buffer, wideband"]
  CD["Common-drain: gate in, source out -- voltage buffer, gain ~1"]
```

## The bandwidth tradeoff

Gain is not free. The common-source stage's bandwidth falls as its gain (and
load resistance) rises - the **gain-bandwidth product** is roughly constant. The
next lessons make this precise, but the intuition is already here: a big $R_D$
means big gain and a big output time constant.

```spice
* Common-source amplifier, .ac sweep
M1 out in 0 0 nmos W=20u L=0.5u
Rd out vdd 10k
Vdd vdd 0 1.8
Vin in 0 0.9 AC 1
.model nmos NMOS (VTO=0.6 KP=120u LAMBDA=0.1)
.ac dec 20 1k 1G
```

```python
gm, ro, Rd = 2e-3, 50e3, 10e3
Av_cs = -gm * (ro * Rd) / (ro + Rd)   # common-source, inverting
Av_cd = gm * 1e3 / (1 + gm * 1e3)     # source follower, ~1
Rin_cg = 1 / gm                       # common-gate input resistance
print(Av_cs, Av_cd, Rin_cg)
```

**Real-world:** an audio preamp chains a common-source gain stage into a
source-follower output buffer; a radio front-end uses a common-gate stage for its
wide bandwidth; the source follower is the readout buffer in CMOS camera pixels.

**Next:** how to make the stable bias currents these stages need - current
mirrors.

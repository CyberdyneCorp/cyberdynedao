# Applications and the throughline

Everything in this track converges in real mixed-signal systems. This lesson maps
the blocks onto products and ties the whole story together.

## Where the blocks land

| System | Analog/mixed-signal blocks at work |
|--------|------------------------------------|
| **Smartphone radio** | LNA (common-gate), PLL synthesizer, delta-sigma/SAR ADC, current-steering DAC, bandgap |
| **Audio codec** | delta-sigma ADC + DAC, SC filters, OTAs, low-noise input amp |
| **CMOS camera** | source-follower pixel, correlated double sampling (flicker cancel), column SAR ADCs, bandgap |
| **Medical (ECG/EEG)** | high-CMRR instrumentation diff pair, chopper-stabilized amp, delta-sigma ADC |
| **Power management (PMIC)** | bandgap reference, error op-amp + feedback, PWM, current sensing |
| **Wireline link (SerDes)** | CDR PLL, pipeline/flash ADC, equalizers, current-mode drivers |

## A worked system: a sensor-to-digital chain

Consider digitizing a microvolt sensor. The path uses **every** course:

```mermaid
flowchart LR
  SENS["sensor (uV)"] --> INA["instrumentation amp: high CMRR diff pair"]
  INA --> AAF["anti-alias SC filter (OTA)"]
  AAF --> ADC["delta-sigma ADC: oversample + noise-shape"]
  ADC --> DEC["decimation filter -> 24-bit words"]
  BG["bandgap reference"] --> ADC
  PLL["PLL clock"] --> ADC
```

The diff pair (Basics) sets CMRR; feedback and noise (Intermediate) set accuracy
and floor; the bandgap sets full-scale; the PLL clocks the sampling; the ADC
(Advanced) sets resolution. The chain is only as good as its weakest block.

## The figures of merit, unified

The whole field optimizes a small set of numbers against each other:

```plot
{"title": "The eternal analog tradeoff triangle (qualitative)", "xLabel": "design effort axis", "yLabel": "relative cost", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "9 - 0.7*x", "label": "noise floor (lower = more power/area)", "color": "#dc2626"}, {"expr": "1 + 0.7*x", "label": "power & area", "color": "#2563eb"}, {"expr": "5", "label": "speed target", "color": "#16a34a"}]}
```

Push noise down (more SNR/ENOB) and you spend power and area; push speed up and
you spend power and lose resolution. The **Walden** and **Schreier** ADC
figures-of-merit (energy per conversion-step, and SNR-bandwidth per watt) make
this tradeoff a single comparable number across chips.

## The throughline

A MOSFET biased in saturation is a transconductor ($g_m$, $r_o$). Pairs of them
make differential amplifiers; mirrors bias them; two stages and feedback make a
precise op-amp; capacitors and clocks make switched-capacitor filters and sampling;
quantization plus oversampling and noise shaping make data converters; and
feedback on phase makes the clocks that run them. From one transistor's square law
to a 24-bit audio chip, it is the same handful of ideas - $g_m r_o$, feedback,
matching, noise, and sampling - composed over and over.

```spice
* The smallest complete mixed-signal cell: bandgap-biased S/H feeding a comparator
Vbg ref 0 1.2
Ssh in cap clk 0 sw
Csh cap 0 1p
Acmp out cap ref comparator
.model sw SW(Ron=200 Roff=1G Vt=0.5)
.model comparator d_comparator
.tran 1n 2u
```

```python
gm, ro = 1e-3, 80e3
intrinsic_gain = gm * ro            # the unit of analog currency
N_bits = 16
snr = 6.02 * N_bits + 1.76          # the unit of converter currency
print(intrinsic_gain, snr)
# From g_m r_o to SNR: the whole track in two numbers.
```

**Real-world:** the engineer who can reason from the transistor's $g_m r_o$ up to
a system's ENOB and jitter budget is the one who can architect the next radio,
sensor, or converter. The components and nodes shrink every generation; the
physics and the tradeoffs do not.

**Next:** the final check.

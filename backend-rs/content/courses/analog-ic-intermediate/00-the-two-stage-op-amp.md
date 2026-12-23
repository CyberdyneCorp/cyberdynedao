# The two-stage op-amp

A single stage gives gain $g_m r_o$ (~30-50 dB) - not enough for a precise op-
amp. Cascade two and you multiply the gains. The **two-stage Miller op-amp** is
the textbook workhorse and still ships in countless real chips.

## The topology

```mermaid
flowchart LR
  INP["v+"] --> DIFF["stage 1: diff pair + mirror load"]
  INN["v-"] --> DIFF
  DIFF --> CC["Miller cap Cc"]
  DIFF --> GAIN["stage 2: common-source gain"]
  CC --> GAIN
  GAIN --> OUT["output"]
```

- **Stage 1** is a differential pair with an active (mirror) load: high gain,
  converts differential to single-ended, sets the input offset and most of the
  noise.
- **Stage 2** is a common-source gain stage: adds more gain and provides the
  output swing.
- **$C_c$** is the **Miller compensation capacitor** between the stages (stability
  lesson).

## The gain

The total DC gain is the product of the two stage gains:

$$A_0 = \underbrace{g_{m1}(r_{o2}\parallel r_{o4})}_{\text{stage 1}} \cdot \underbrace{g_{m6}(r_{o6}\parallel r_{o7})}_{\text{stage 2}} \approx (g_m r_o)^2.$$

Two stages of ~50 dB give ~100 dB (a gain of $10^5$) - plenty to make feedback
precise. Slide the per-stage gain and watch the total climb:

```plot
{"title": "Two-stage gain stacks: total dB = 2 x stage dB (slide stage gain)", "xLabel": "stage gain (V/V)", "yLabel": "total gain (dB)", "xRange": [10, 400], "yRange": [0, 110], "grid": true, "controls": [{"name": "k", "range": [1, 2], "value": 1, "label": "extra stage-gain multiplier"}], "functions": [{"expr": "40*log10(k*x)", "label": "20 log10(gain^2)"}]}
```

## The output stage

The common-source second stage has high output resistance - fine for driving an
on-chip capacitive load, poor for driving a resistor or pin. When an op-amp must
drive a real load, designers add a **class-AB output stage** (a push-pull source/
emitter follower) that delivers current both ways with low distortion and low
quiescent power.

```spice
* Two-stage op-amp skeleton (stage 1 diff pair, stage 2 CS, Cc compensation)
M1 o1 inp tail 0 nmos W=20u L=0.5u
M2 o2 inn tail 0 nmos W=20u L=0.5u
M6 out o2  0   0 nmos W=40u L=0.5u
Cc o2 out 1p
Itail tail 0 100u
Vdd vdd 0 1.8
.model nmos NMOS (VTO=0.6 KP=120u LAMBDA=0.1)
.op
```

```python
gm1, gm6 = 1e-3, 2e-3
ro_stage1 = 80e3 * 100e3 / (80e3 + 100e3)
ro_stage2 = 50e3 * 60e3 / (50e3 + 60e3)
A1 = gm1 * ro_stage1
A2 = gm6 * ro_stage2
A0 = A1 * A2
print(A1, A2, A0)        # ~ (g_m r_o)^2, ~100 dB
```

**Real-world:** the classic 741 and nearly every general-purpose CMOS op-amp use
this two-stage-with-output-buffer recipe. The numbers (gain, swing, drive) on an
op-amp datasheet map directly onto these three blocks.

**Next:** the feedback that turns raw gain into precision - and the price,
stability.

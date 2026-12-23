# Comparators & the Schmitt trigger

So far the op-amp has lived in its **linear** region, held there by negative
feedback. Remove that feedback (or add **positive** feedback) and the op-amp
becomes **non-linear**: its huge gain slams the output to a supply rail. That's
not a bug - it's the basis of a whole family of decision-making circuits.

## The comparator: a 1-bit analog-to-digital decision

With no feedback, the op-amp compares its two inputs and saturates:

$$V_{out} = \begin{cases} +V_{sat} & V_+ > V_- \\ -V_{sat} & V_+ < V_- \end{cases}$$

It answers one question - "is this voltage above that one?" - and is the front
door of every ADC, zero-crossing detector, and threshold alarm.

## The problem: chatter

A real signal has noise. When it dawdles near the threshold, the comparator
flips back and forth many times - **chatter** - because every noise wiggle
crosses the single trip point.

## The fix: hysteresis (the Schmitt trigger)

Add a little **positive feedback** and you get **two** thresholds: an upper trip
point $V_{TH+}$ and a lower one $V_{TH-}$. Once the output flips, the input must
travel all the way to the *other* threshold to flip it back - so noise smaller
than the gap $V_{TH+}-V_{TH-}$ can't cause a false transition. This is the
**Schmitt trigger**, and its transfer characteristic is a **hysteresis loop**:

```plot
{"title": "Schmitt trigger hysteresis loop (slide the gap H)", "xLabel": "input Vin", "yLabel": "output", "xRange": [-2.2, 2.2], "yRange": [-1.4, 1.4], "grid": true, "controls": [{"name": "H", "range": [0.1, 1.5], "value": 0.6, "label": "hysteresis half-gap H"}], "parametric": [{"x": "2*sin(t)", "y": "(cos(t)>0)*sign(2*sin(t)-H) + (1-(cos(t)>0))*sign(2*sin(t)+H)", "range": [0, 6.2832], "label": "Vout vs Vin"}]}
```

The loop is the giveaway: going **right** (input rising) the output flips at
$+H$; coming **back left** it doesn't flip until $-H$. For a non-inverting Schmitt
trigger the thresholds are set by the feedback divider,
$V_{TH\pm} \approx \pm V_{sat}\,\dfrac{R_1}{R_2}$.

```mermaid
flowchart LR
  VIN["Vin"] --> CMP["comparator"]
  CMP --> VOUT["Vout (rail to rail)"]
  VOUT --> R2["R2"] --> NPLUS(("V+"))
  NPLUS --> R1["R1"] --> GND["ref"]
  NPLUS --> CMP
```

## More patterns and a warning

- **Window comparator** - two comparators flag "inside a voltage band" (under/over
  detection).
- **Relaxation oscillator** - a Schmitt trigger plus an RC makes a square-wave
  oscillator (the link to the next lesson... and the 555).
- **Use a real comparator** (e.g. LM393) for fast, clean switching. An op-amp run
  open-loop as a comparator is slow to recover from saturation and sometimes
  unsafe for its inputs.

```matlab
Vsat = 12; R1 = 10e3; R2 = 100e3;
Vth = Vsat * R1/R2;            % +/- trip points -> +/-1.2 V (hysteresis gap 2.4 V)
```

```python
Vsat, R1, R2 = 12, 10e3, 100e3
Vth = Vsat * R1/R2             # +/- trip points
```

> **Practical insight:** any time you turn a noisy or slow analog signal into a
> clean digital edge, reach for **hysteresis**. Size the gap larger than your
> noise, smaller than your real signal swing.

**Next:** nonlinearity *inside* the loop - precision and function circuits.

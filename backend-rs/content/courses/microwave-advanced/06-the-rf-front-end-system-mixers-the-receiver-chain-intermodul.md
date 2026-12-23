# The RF front-end & system: mixers, the receiver chain & intermodulation

Individual blocks become a **radio** when chained into a front-end. The dominant
architecture is the **superheterodyne** receiver: translate the incoming signal to
a fixed **intermediate frequency (IF)** where filtering and amplification are easy.

## The mixer: frequency translation

A **mixer** multiplies the incoming RF by a **local oscillator (LO)**, producing
sum and difference frequencies:

$$\cos(\omega_{RF}t)\cos(\omega_{LO}t) =
\tfrac{1}{2}\cos((\omega_{RF}-\omega_{LO})t) +
\tfrac{1}{2}\cos((\omega_{RF}+\omega_{LO})t).$$

A filter keeps the difference (the IF). This shifts a station from, say, 100 MHz
down to a 10.7 MHz IF where the selective filter lives - the same IF regardless of
which station you tune, because you retune the LO.

## The receiver chain

```mermaid
flowchart LR
  ANT["antenna"] --> PRE["preselect filter"]
  PRE --> LNA["LNA"]
  LNA --> MIX["mixer"]
  LO["tunable LO"] --> MIX
  MIX --> IF["IF filter + gain"]
  IF --> DET["demodulator / ADC"]
```

Order matters: the **LNA before the mixer** (mixers are noisy and lossy), the
**preselect filter** before the LNA to reject out-of-band energy, and the sharp
**IF filter** doing the channel selection.

## Intermodulation and dynamic range

Real amplifiers and mixers are slightly **nonlinear**, so two input tones $f_1,
f_2$ create **intermodulation** products. The nasty ones are **third-order** at
$2f_1 - f_2$ and $2f_2 - f_1$ - they land *in band* and cannot be filtered out.
Their power rises **3x faster** (in dB) than the wanted signal, so they cross at
the extrapolated **third-order intercept point (IP3)**:

```plot
{"title": "Output power vs input: fundamental and 3rd-order IM meet at IP3", "xLabel": "input power (dBm)", "yLabel": "output power (dBm)", "xRange": [-40, 5], "yRange": [-80, 20], "grid": true, "functions": [{"expr": "x + 20", "label": "fundamental (slope 1)", "color": "#2563eb"}, {"expr": "3*x + 20", "label": "3rd-order IM (slope 3)", "color": "#dc2626"}]}
```

The higher the IP3, the more **linear** the device and the larger its **spurious-
free dynamic range** - the gap between the noise floor and where distortion
appears. Receivers trade gain (sensitivity) against linearity (handling strong
nearby signals).

## Other system effects

- **Image frequency**: a signal at the "mirror" of the LO also lands on the IF -
  killed by the preselect filter or an **image-reject** mixer.
- **Direct-conversion (zero-IF)** receivers mix straight to baseband - simpler,
  but face DC offset and 1/f noise. Dominant in modern integrated radios.

## Real applications

- Your **phone's radio** is a highly integrated direct-conversion transceiver.
- A **spectrum analyzer** is a precision swept superheterodyne receiver.
- **Software-defined radio (SDR)** digitizes near the antenna and does the rest in
  DSP.

```matlab
f_RF = 100e6; f_LO = 89.3e6;
f_IF = f_RF - f_LO                 % 10.7 MHz IF
% IP3 example: IIP3 from a two-tone test
P_fund = -20; P_im3 = -60;         % dBm
IIP3 = P_fund + (P_fund - P_im3)/2;  % -10 dBm
```

```python
f_RF, f_LO = 100e6, 89.3e6
f_IF = f_RF - f_LO                 # 10.7 MHz
P_fund, P_im3 = -20, -60           # dBm
IIP3 = P_fund + (P_fund - P_im3)/2 # -10 dBm
```

> **Practical insight:** sensitivity is set at the **front** (LNA noise figure);
> linearity (IP3) is usually limited at the **back** (mixer, later amps handling
> the biggest signals). Good receiver design balances both against each other.

**Next:** the cutting edge - mmWave, 5G, and radar.

# Advanced signal integrity: crosstalk, ISI, eye diagrams & S-parameters

At multi-gigabit speeds, a channel is no longer "fast wire" - it is a frequency-
dependent filter that smears and closes the data. Advanced SI is about
**quantifying** that damage.

## Inter-symbol interference (ISI)

A real channel has **loss that rises with frequency** (copper skin effect and
dielectric loss). High-frequency content is attenuated more, so a sharp bit edge
**spreads in time** and bleeds into neighbouring bits - **ISI**. The previous bits
leave a tail that shifts where the current bit crosses the threshold.

## The eye diagram: the SI scorecard

Overlay every bit period of a long random data stream on top of each other and you
get an **eye diagram**. A clean channel gives a wide-open "eye"; loss, ISI,
crosstalk and jitter **close** it. Receivers need a minimum **eye height**
(voltage margin) and **eye width** (timing margin) to recover data. A stylised eye
- two crossing transition bundles framing the open centre:

```plot
{"title": "Eye diagram outline: transitions cross, the open centre is the eye", "xLabel": "time within bit period (UI)", "yLabel": "voltage", "xRange": [0, 1], "yRange": [-1.3, 1.3], "grid": true, "parametric": [{"x": "t", "y": "tanh(6*(t-0.5))", "range": [0, 1], "label": "rising edges", "color": "#2563eb"}, {"x": "t", "y": "-tanh(6*(t-0.5))", "range": [0, 1], "label": "falling edges", "color": "#dc2626"}, {"x": "t", "y": "1", "range": [0, 1], "label": "high level", "color": "#16a34a"}, {"x": "t", "y": "-1", "range": [0, 1], "label": "low level", "color": "#16a34a"}]}
```

The vertical gap at the centre is the eye **height**; the horizontal span at the
threshold is the eye **width**. ISI and crosstalk shrink both.

## Channel loss closes the eye

Insertion loss grows with frequency, so a faster bit rate (more high-frequency
content) suffers more. Slide the per-length loss and watch eye opening collapse as
data rate rises:

```plot
{"title": "Eye opening vs data rate (slide channel loss)", "xLabel": "data rate (Gbps)", "yLabel": "relative eye opening", "xRange": [1, 25], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "loss", "range": [0.1, 1.5], "value": 0.5, "label": "loss factor (dB/Gbps/in)"}], "functions": [{"expr": "exp(-loss*x/8)", "label": "eye opening"}]}
```

The cure at high speed is **equalization** - pre-emphasis at the transmitter and
**CTLE/DFE** at the receiver boost the attenuated highs to reopen the eye.

## S-parameters: the language of high-speed channels

Above ~1 GHz we characterise interconnects by **scattering parameters**
(S-parameters), measured with a vector network analyser or simulated:

- $S_{11}$ - **return loss** (how much reflects back; want it very negative dB).
- $S_{21}$ - **insertion loss** (how much gets through; want it near 0 dB).
- Differential and crosstalk terms ($S_{dd21}$, near/far-end crosstalk).

These feed channel simulators that predict the eye before fabrication.

```matlab
% Insertion loss magnitude to dB
S21 = 0.5;                          % linear (half the amplitude through)
S21_dB = 20*log10(S21);             % -6 dB
fknee = 0.35/50e-12;                % 50 ps edge -> 7 GHz content
```

```python
import numpy as np
S21 = 0.5
S21_dB = 20*np.log10(S21)           # -6 dB
fknee = 0.35/50e-12                 # 7 GHz content
```

> **Practical insight:** at >5 Gbps, simulate the **channel** (trace + vias +
> connectors + package) from S-parameters and check the eye before you build.
> Most high-speed failures are designed in, then discovered on a $50k respin.

**Next:** keeping the supply quiet - power integrity and PDN analysis.

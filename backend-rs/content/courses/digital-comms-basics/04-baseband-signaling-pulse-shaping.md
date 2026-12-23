# Baseband signaling & pulse shaping

Before any radio carrier, bits become a **baseband** waveform: a stream of
pulses. *How* you shape those pulses sets the bandwidth and the error rate.

## Line codes

A **line code** maps bits to voltage levels. Common choices:

| Line code | 1 / 0 mapping | Property |
|-----------|---------------|----------|
| NRZ | +V / -V held | simple, but no guaranteed transitions |
| RZ | pulse returns to 0 mid-bit | more transitions, double the bandwidth |
| Manchester | edge mid-bit | self-clocking (used in 10BASE-T Ethernet) |
| Bipolar/AMI | alternate polarity for 1s | no DC, used in T1 lines |

## The ISI problem and the Nyquist criterion

Real pulses spread in time. If pulse $k$ still has energy at the sampling instant
of pulse $k+1$, symbols smear into each other -- **inter-symbol interference
(ISI)**. The **Nyquist ISI criterion** says a pulse causes zero ISI if it is
**zero at every other symbol instant**. The ideal sinc pulse does this but is
fragile; the practical fix is the **raised-cosine** pulse, which trades a little
extra bandwidth (the **roll-off** $\alpha$) for graceful, realizable behavior:

$$B = \frac{R_s}{2}(1 + \alpha), \qquad 0 \le \alpha \le 1.$$

Slide the roll-off and watch the raised-cosine spectrum widen from a brick wall
($\alpha = 0$) to a gentle skirt:

```plot
{"title": "Raised-cosine spectrum vs roll-off alpha (Rs/2 = 1)", "xLabel": "frequency f (normalized to Rs/2)", "yLabel": "|H(f)|", "xRange": [0, 2.2], "yRange": [0, 1.2], "grid": true, "controls": [{"name": "a", "range": [0.05, 1], "value": 0.35, "label": "roll-off alpha"}], "functions": [{"expr": "(abs(x) <= 1-a)*1 + (abs(x) > 1-a)*(abs(x) <= 1+a)*0.5*(1 + cos(pi/(2*a)*(abs(x)-1+a)))", "label": "raised-cosine |H(f)|"}]}
```

## The eye diagram

Overlay many symbol periods of the received waveform and you get the **eye
diagram** -- the single most useful picture in digital comms. A wide-open eye
means easy detection; ISI and noise close the eye. Its vertical opening is the
noise margin; its horizontal opening is the timing margin.

```mermaid
flowchart LR
  BITS["bit stream"] --> LC["line coder"]
  LC --> PS["pulse-shaping filter (raised-cosine)"]
  PS --> CH["channel"]
  CH --> RX["receive filter + sampler"]
```

```matlab
alpha = 0.35; Rs = 1e6;
B = Rs/2*(1+alpha);          % occupied bandwidth -> 675 kHz
```

```python
alpha, Rs = 0.35, 1e6
B = Rs/2*(1+alpha)           # 675 kHz
```

> **Practical insight:** roll-off is a knob you tune. Wi-Fi and LTE use modest
> roll-off (around 0.1-0.3) to save spectrum; simpler links use 0.5 for easier
> filters.

**Next:** lifting baseband onto a carrier -- digital modulation.

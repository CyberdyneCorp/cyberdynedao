# Spectra & pulse shaping

A symbol is sent as a **pulse**. The pulse's *shape* sets the signal's bandwidth
and whether neighboring symbols smear into each other - **inter-symbol
interference** (ISI).

## The problem with square pulses

A rectangular pulse is compact in time but its spectrum is a **sinc** - wide
tails that spill into adjacent channels. Conversely an ideal **brick-wall**
spectrum gives a sinc pulse in time, whose ringing causes ISI. You cannot have
both perfectly; you engineer the trade.

```plot
{"title": "Sinc pulse: a band-limited symbol shape (zeros at integer symbol times)", "xLabel": "time / symbol", "yLabel": "amplitude", "xRange": [-4, 4], "yRange": [-0.35, 1.1], "grid": true, "functions": [{"expr": "sin(pi*x)/(pi*x + (x==0))", "label": "sinc pulse"}]}
```

Notice the sinc is **zero at every other integer** - so if you sample exactly at
the symbol centers, neighbors contribute nothing. That is the **Nyquist ISI
criterion**.

## The raised-cosine pulse

The practical workhorse is the **raised-cosine** pulse, with a **roll-off
factor** $\alpha$ between 0 and 1. It keeps the zero-ISI property while trading a
little excess bandwidth ($1+\alpha$ times the minimum) for gentler, shorter
tails. Slide $\alpha$ to widen the spectrum but tame the time-domain ringing:

```plot
{"title": "Raised-cosine spectrum: roll-off alpha trades bandwidth for gentleness", "xLabel": "frequency / symbol rate", "yLabel": "|H|", "xRange": [-1, 1], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "a", "range": [0.05, 1], "value": 0.35, "label": "roll-off alpha"}], "functions": [{"expr": "(abs(x) < (1-a)/2)*1 + (abs(x) >= (1-a)/2)*(abs(x) <= (1+a)/2)*0.5*(1 + cos(pi/a*(abs(x) - (1-a)/2)))", "label": "raised cosine |H|"}]}
```

Typical systems use $\alpha = 0.2$ to $0.35$ (LTE uses ~$0.22$): a small
bandwidth penalty for robust, ISI-free detection.

```mermaid
flowchart LR
  BITS["bit stream"] --> MAP["map to symbols (QAM)"]
  MAP --> RRC["root-raised-cosine filter"]
  RRC --> UP["upconvert to carrier"]
```

```matlab
alpha = 0.35; Rs = 1e6;            % roll-off, symbol rate
BW = (1 + alpha)*Rs;               % occupied bandwidth -> 1.35 MHz
```

```python
alpha, Rs = 0.35, 1e6
BW = (1 + alpha)*Rs                # occupied bandwidth -> 1.35 MHz
```

> **Practical insight:** the filter is usually split as **root-raised-cosine** at
> both transmitter and receiver; the two multiply to a full raised cosine, and
> the receiver half also acts as a matched filter that maximizes SNR.

**Next:** the hard ceiling on data rate - Shannon's law.

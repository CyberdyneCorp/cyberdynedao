# Signal conditioning

A raw sensor signal is usually too small, too noisy, or sitting at the wrong
voltage level for the **analog-to-digital converter** (ADC) that follows.
**Signal conditioning** is the analog electronics between the sensor and the ADC
that fixes all three. A thermocouple, for example, puts out only **microvolts**
per degree - useless until you amplify it.

```mermaid
flowchart LR
  S["sensor"] --> AMP["amplify"]
  AMP --> FILT["filter"]
  FILT --> LVL["level shift"]
  LVL --> ADC["ADC"]
```

## The three core jobs

1. **Amplification** - boost a small signal to use the ADC's full range. This is
   an **op-amp** job (see the Electronics track): a non-inverting amp gives gain
   $1 + R_f/R_{in}$, and an **instrumentation amplifier** amplifies the tiny
   *difference* across a bridge while rejecting shared noise.
2. **Filtering** - a low-pass filter removes high-frequency noise and (crucially)
   acts as the **anti-aliasing filter** before sampling. The RC cutoff is
   $f_c = 1/(2\pi R C)$.
3. **Level shifting** - move and scale the signal so it lands inside the ADC's
   input window (e.g. 0 to 3.3 V). Output is $V_{adc} = G\,V_{sensor} + V_{shift}$.

## Match the sensor to the ADC window

If your sensor swings -0.2 to +0.2 V but the ADC wants 0 to 3.3 V, you waste
almost all the ADC's resolution unless you amplify and shift. Slide the gain to
fill the window:

```plot
{"title": "Conditioning a +/-0.2 V sensor into a 0-3.3 V ADC window (slide gain)", "xLabel": "sensor voltage (V)", "yLabel": "ADC input (V)", "xRange": [-0.2, 0.2], "yRange": [0, 3.3], "grid": true, "controls": [{"name": "G", "range": [2, 8], "value": 7, "label": "gain G"}], "functions": [{"expr": "G*x + 1.65", "label": "G*Vsensor + 1.65 V shift"}]}
```

The low-pass filter's job is clearest in the frequency domain - signal passes,
high-frequency noise is attenuated (slide the cutoff):

```plot
{"title": "Anti-noise low-pass filter (slide cutoff fc)", "xLabel": "frequency f (Hz)", "yLabel": "gain |H|", "xRange": [1, 1000], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "fc", "range": [20, 400], "value": 100, "label": "cutoff fc (Hz)"}], "functions": [{"expr": "1/sqrt(1+(x/fc)^2)", "label": "low-pass |H|"}]}
```

```matlab
G = 7; Vshift = 1.65;             % gain and mid-rail shift
Vsensor = 0.1;                    % +0.1 V
Vadc = G*Vsensor + Vshift;        % 2.35 V -> inside 0-3.3 V window
```

```python
G, Vshift = 7, 1.65               # gain and mid-rail shift
Vsensor = 0.1                     # +0.1 V
Vadc = G*Vsensor + Vshift         # 2.35 V
```

> **Practical insight:** condition close to the sensor and amplify **early** -
> once noise rides on a tiny signal, no later amplifier can separate them. Gain
> first, then send the bigger signal down the wire.

**Next:** the classic way to read a resistive sensor - the bridge.

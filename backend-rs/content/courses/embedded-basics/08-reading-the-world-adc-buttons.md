# Reading the world: ADC & buttons

The world is analog - temperatures, light, voltages, audio. An **ADC**
(Analog-to-Digital Converter) turns a voltage into a number the CPU can use, and
buttons (deceptively simple) need **debouncing** to read reliably.

## The ADC: sampling and quantising

An ADC measures an input voltage against a reference $V_{ref}$ and reports an
integer code. With $N$ bits the range $0..V_{ref}$ splits into $2^N$ steps:

$$\text{code} = \left\lfloor \frac{V_{in}}{V_{ref}}\,(2^N - 1) \right\rfloor,
\qquad \text{resolution} = \frac{V_{ref}}{2^N}.$$

A 12-bit ADC (common on Cortex-M) gives 4096 steps; on a 3.3 V reference that is
~0.8 mV per step. More bits = finer steps - the staircase that maps voltage to
code gets taller as you add resolution:

```plot
{"title": "ADC transfer: more bits = more steps (slide bit depth)", "xLabel": "input fraction of Vref", "yLabel": "ADC code / max", "xRange": [0, 1], "yRange": [0, 1.05], "grid": true, "controls": [{"name": "levels", "range": [4, 32], "value": 8, "label": "quantisation levels"}], "functions": [{"expr": "floor(x*levels)/levels", "label": "quantised code (normalised)"}]}
```

You also must respect the **sampling rate**: to capture a signal you must sample
at more than twice its highest frequency (the Nyquist rate), or you get
**aliasing** (a fast signal masquerading as a slow one).

## Buttons bounce

A mechanical switch does not close cleanly - its contacts physically **bounce**
for a few milliseconds, producing a burst of fake transitions. Read it raw and
one press registers as many. The noisy contact signal looks like this:

```plot
{"title": "A bouncing contact: many fast edges around one real press", "xLabel": "time (ms)", "yLabel": "raw pin level", "xRange": [0, 12], "yRange": [-0.2, 1.3], "grid": true, "functions": [{"expr": "(x>2)*( ((x<5)*( (sin(18*x)>0)*1 )) + (x>=5)*1 )", "label": "raw bouncing input"}]}
```

## Debouncing: trust a level only if it is stable

The standard fix: sample the pin periodically and only accept a new state after
it has read the same value for a few consecutive samples (e.g. 20 ms of
stability). Hardware (an RC + Schmitt trigger) can help, but firmware debouncing
is cheap and flexible.

```c
// Accept a change only after it is stable for STABLE samples (polled in a tick)
if (raw == last_raw) { stable_count++; }
else { stable_count = 0; last_raw = raw; }
if (stable_count >= STABLE) { button_state = raw; }
```

```python
if raw == last_raw:
    stable_count += 1
else:
    stable_count = 0
    last_raw = raw
if stable_count >= STABLE:
    button_state = raw
```

> **Practical insight:** debounce in the **time domain** (require stability),
> not by adding delays in the main loop. Around 10-30 ms is the usual window -
> long enough to outlast bounce, short enough to feel instant.

**Next:** put debouncing and PWM together in a runnable lab.

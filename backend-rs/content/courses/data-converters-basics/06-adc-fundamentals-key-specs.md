# ADC fundamentals & key specs

An **analog-to-digital converter (ADC)** maps an input voltage to the nearest
$N$-bit code. Beyond resolution, real parts are judged by **static** and
**dynamic** specs.

**Static (linearity)**
- **DNL** (differential non-linearity): how much each code's width deviates from
  one ideal LSB. $\mathrm{DNL} < -1\,\mathrm{LSB}$ means a **missing code**.
- **INL** (integral non-linearity): the running sum of DNL — how far the
  transfer curve bends away from the ideal straight line.

**Dynamic (from an FFT of the output)**
- **SNR** — signal power over noise power.
- **SFDR** (spurious-free dynamic range) — distance from the signal to the
  largest spur (often a harmonic).
- **ENOB** (effective number of bits): the *real* resolution after all noise and
  distortion,

$$\mathrm{ENOB} = \frac{\mathrm{SINAD} - 1.76}{6.02}.$$

So a "12-bit" ADC measuring an ENOB of 10.5 is honestly a 10.5-bit part. The
INL/DNL curve below shows a transfer that bends and has one wide code:

```plot
{"title": "INL: real transfer bending away from the ideal line", "xLabel": "input code", "yLabel": "output (LSB)", "xRange": [0, 8], "yRange": [0, 9], "functions": [{"expr": "x", "label": "ideal", "color": "#94a3b8"}, {"expr": "x + 0.5*sin(x)", "label": "real (INL error)", "color": "#dc2626"}]}
```

**Next:** the circuit that freezes the input while the ADC decides.


# Signal conditioning and the ADC chain

Raw sensor signals are rarely ready for a microcontroller's ADC. **Signal conditioning** amplifies, filters, levels and protects them. The canonical chain is **amplify -> filter -> level-shift -> sample**.

An **op-amp** sets gain: a non-inverting stage gives $G=1+R_f/R_g$, an inverting stage $G=-R_f/R_{in}$. An **instrumentation amplifier** rejects common-mode noise (a bridge sitting on a 2.5 V common mode) with high CMRR — essential for strain gauges and thermocouples.

The **anti-aliasing filter** is a low-pass set below $f_s/2$. A first-order RC has cutoff $f_c=1/(2\pi RC)$ and rolls off at 20 dB/decade:
$$|H(f)|=\frac{1}{\sqrt{1+(f/f_c)^2}}.$$

```plot
{"title": "First-order low-pass magnitude (fc = 1)", "xLabel": "f / fc", "yLabel": "|H|", "xRange": [0,8], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "1/sqrt(1 + x^2)", "label": "|H(f)|", "color": "#2563eb"}]}
```

Finally the ADC quantises: an $N$-bit converter over $V_{FS}$ has LSB $q=V_{FS}/2^N$, so code $=\mathrm{round}(V_{in}/q)$.

```python
import numpy as np
N, Vfs = 12, 3.3
q = Vfs / 2**N                         # LSB size
def adc(v): return int(round(np.clip(v,0,Vfs)/q))
print(f"LSB = {q*1e3:.2f} mV; reading 1.65 V -> code {adc(1.65)}")
```

**Next:** the microcontroller core that runs the loop.

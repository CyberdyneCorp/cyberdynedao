
# Voltammetry & cyclic voltammetry

In **voltammetry** we *apply* a potential to a working electrode and measure the
resulting **current**, which reports how fast a species is oxidised or reduced.
**Cyclic voltammetry (CV)** sweeps the potential linearly up and back down,
tracing a current-potential loop that fingerprints the electrochemistry.

For a reversible, diffusion-controlled couple the peak current obeys the
**Randles-Sevcik equation**:

$$i_p = 2.69\times10^{5}\,n^{3/2}\,A\,D^{1/2}\,C\,v^{1/2},$$

so peak current scales with the **square root of scan rate** $v$ and linearly
with concentration $C$ — a diagnostic of diffusion control:

```plot
{"title": "Randles-Sevcik: peak current vs sqrt(scan rate)", "xLabel": "scan rate v (V/s)", "yLabel": "peak current i_p (uA)", "xRange": [0, 10], "yRange": [0, 12], "grid": true, "functions": [{"expr": "3.6*sqrt(x)", "label": "i_p ~ sqrt(v)", "color": "#2563eb"}]}
```

A reversible couple shows a forward and reverse peak separated by about
$59/n\,\text{mV}$ with equal heights. **Stripping voltammetry** pre-concentrates
trace metals onto the electrode before the sweep, pushing detection limits into
the parts-per-trillion range.

```mermaid
flowchart LR
  WE["Working electrode"] --> POT["Potentiostat (apply E, read i)"]
  RE["Reference electrode"] --> POT
  CE["Counter electrode"] --> POT
  POT --> CV["Voltammogram (i vs E)"]
```

These current-based methods are cheap, fast and exquisitely sensitive — the
backbone of glucose biosensors and trace-metal monitoring.

**Next:** check your understanding.

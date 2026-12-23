# Range & velocity resolution

Two limits decide whether a radar can tell two targets apart.

**Range resolution** depends only on the **waveform bandwidth** $B$:

$$\Delta R = \frac{c}{2 B}.$$

More bandwidth → finer range cells. A 150 MHz bandwidth gives $\Delta R = 1$ m;
1.5 GHz gives 10 cm. This is why high-resolution and imaging radars are
wideband — and why pulse compression (large $\tau B$) matters.

**Velocity (Doppler) resolution** depends on the **coherent dwell time** $T_d$ —
how long you observe the target across a burst of pulses:

$$\Delta f_d = \frac{1}{T_d} \quad\Rightarrow\quad \Delta v = \frac{\lambda}{2 T_d}.$$

Longer dwell → finer velocity bins. Both follow the same Fourier rule:
**resolution is the reciprocal of the observation extent** — in frequency for
range, in time for velocity.

Range resolution improves (the cell shrinks) as bandwidth grows:

```plot
{"title": "Range resolution vs bandwidth (ΔR = c / 2B)", "xLabel": "bandwidth B (MHz)", "yLabel": "range resolution (m)", "xRange": [10, 500], "yRange": [0, 16], "functions": [{"expr": "150/x", "label": "ΔR = 150 / B[MHz]  m", "color": "#2563eb"}], "points": [{"x": 150, "y": 1, "label": "150 MHz → 1 m", "color": "#16a34a", "size": 7}, {"x": 50, "y": 3, "label": "50 MHz → 3 m", "color": "#dc2626", "size": 7}]}
```

The waveform's joint range-Doppler behaviour is captured by the **ambiguity
function**, which makes explicit that you cannot have arbitrarily fine range *and*
velocity resolution from the same finite waveform.

**Next:** the full equation once clutter, noise and losses are in.

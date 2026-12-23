# MIMO & spatial multiplexing

**MIMO** (multiple-input multiple-output) uses $N_t$ transmit and $N_r$ receive
antennas. Diversity uses the extra antennas for *reliability*; **spatial
multiplexing** uses them for *throughput* — sending **independent data streams**
over the same time and frequency.

The trick: in a rich-scattering channel the $N_t \times N_r$ paths form a matrix
$\mathbf{H}$ that is **invertible**, so the receiver can untangle the streams by
solving a linear system. The number of simultaneous streams is the channel's
**rank**, up to $\min(N_t, N_r)$. Capacity grows roughly **linearly** with that
minimum — for free, without more bandwidth or power:

$$C \approx \min(N_t, N_r)\,\log_2(1 + \text{SNR}).$$

```plot
{"title": "MIMO capacity scales with the number of streams", "xLabel": "SNR (linear)", "yLabel": "capacity (bits/s per Hz, approx)", "xRange": [0, 60], "yRange": [0, 24], "functions": [{"expr": "0.77*sqrt(x)", "label": "1×1 SISO", "color": "#94a3b8"}, {"expr": "2*0.77*sqrt(x)", "label": "2×2 MIMO", "color": "#16a34a"}, {"expr": "4*0.77*sqrt(x)", "label": "4×4 MIMO", "color": "#2563eb"}]}
```

(Each curve shares the concave per-stream capacity shape — a $\sqrt{\cdot}$ proxy
for $\log_2(1+\text{SNR})$ on this linear axis — scaled by the stream count to
show capacity growing *linearly* with $\min(N_t,N_r)$.)

```mermaid
flowchart LR
  D["2 data streams"] --> TX["Tx: 2 antennas"]
  TX -->|H: 2×2 matrix| RX["Rx: 2 antennas"]
  RX --> DEC["solve H⁻¹ → separate streams"]
  DEC --> OUT["2 streams recovered"]
```

The diversity–multiplexing trade-off says you can spend antennas on robustness or
rate (or a mix). MIMO is why a 4×4 LTE link can quadruple throughput in good
conditions — and the foundation for what comes next.

**Next:** scaling MIMO up by an order of magnitude.

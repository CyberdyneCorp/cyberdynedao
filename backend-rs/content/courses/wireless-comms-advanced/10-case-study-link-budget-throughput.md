# Case study: link budget & throughput

Let's size a downlink end to end, reusing everything in the track.

**1. Link budget (does the link close?).** A base station at $P_t = 46$ dBm with
$G_t = 15$ dBi serves a user with $G_r = 0$ dBi. Path loss at the cell edge is
$L = 130$ dB. Received power:

$$P_r = 46 + 15 + 0 - 130 = -69\ \text{dBm}.$$

Noise floor over $B = 20$ MHz: $N = -174 + 10\log_{10}(20\times10^6) + \text{NF}(7)
\approx -94\ \text{dBm}$. So

$$\text{SNR} = P_r - N \approx -69 - (-94) = 25\ \text{dB} \;(\approx 316\ \text{linear}).$$

Plenty of margin — the link closes comfortably.

**2. Throughput (how fast?).** Shannon caps it at
$C = B\log_2(1+\text{SNR}) \approx 20\text{e}6 \times \log_2(317) \approx 166$
Mbps per stream. Real systems hit a fraction of Shannon, but the **levers** are
clear:

```plot
{"title": "Throughput levers: capacity vs SNR, scaled by MIMO streams", "xLabel": "SNR (linear)", "yLabel": "capacity (bits/s per Hz, approx)", "xRange": [0, 320], "yRange": [0, 30], "functions": [{"expr": "0.42*sqrt(x)", "label": "1 stream", "color": "#94a3b8"}, {"expr": "2*0.42*sqrt(x)", "label": "2 MIMO streams", "color": "#16a34a"}, {"expr": "4*0.42*sqrt(x)", "label": "4 MIMO streams", "color": "#2563eb"}]}
```

**Putting it together:** raising SNR (more power, beamforming, closer cells) only
buys you a *logarithmic* gain, but adding **MIMO streams** multiplies capacity
linearly, and adding **bandwidth** (mmWave) multiplies it directly. That is why
5G chases all three — massive MIMO, beamforming and wide mmWave channels — rather
than just turning up the power. A wireless engineer's job is balancing this budget
against range, interference and cost.

**Next:** test what you've learned.

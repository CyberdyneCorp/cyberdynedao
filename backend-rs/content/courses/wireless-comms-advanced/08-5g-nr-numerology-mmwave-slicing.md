# 5G NR: numerology, mmWave & slicing

**5G New Radio (NR)** keeps OFDMA but makes it **flexible** to serve wildly
different needs — broadband, ultra-reliable low-latency control, and massive IoT.

**Numerology.** LTE fixed subcarrier spacing at 15 kHz; NR allows **scalable
spacing** $\Delta f = 15 \times 2^{\mu}$ kHz ($\mu = 0,1,2,\dots$ → 15, 30, 60,
120 kHz). Wider spacing → shorter symbols → lower latency and robustness to the
big Doppler/phase noise at high frequencies. The network picks the numerology to
fit the band and service.

**mmWave.** NR adds bands at **24–100 GHz** with enormous bandwidth (hundreds of
MHz) for multi-Gbps speeds. The cost is severe path loss and blockage, so mmWave
*requires* beamforming and dense small cells — the techniques from earlier
lessons all converge here.

**Network slicing.** A single physical 5G network is partitioned into multiple
**virtual networks**, each tuned to a use case:

```mermaid
flowchart TB
  PHY["one physical 5G network"] --> EMBB["eMBB slice: high throughput (video)"]
  PHY --> URLLC["URLLC slice: ultra-low latency (control, vehicles)"]
  PHY --> MMTC["mMTC slice: massive IoT (sensors)"]
```

Slicing is enabled by a **cloud-native, service-based core** (SBA) where network
functions are software that can be scaled and placed flexibly (including at the
edge). 5G is thus as much a *software* leap as a radio one.

**Next:** put the whole stack together in a worked example.

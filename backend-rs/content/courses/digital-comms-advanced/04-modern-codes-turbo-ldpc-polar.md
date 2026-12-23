# Modern codes: turbo, LDPC & polar

For 50 years a stubborn gap separated real codes from Shannon's limit. Three
families closed it, and they run inside every modern standard.

## Turbo codes (1993): iterate to near-capacity

Two simple convolutional encoders separated by an **interleaver**, decoded by
passing **soft probabilities** back and forth between two decoders that refine
each other's guesses -- "turbo" iteration. Suddenly engineers were within ~0.5 dB
of Shannon. Turbo codes powered 3G/4G data channels and many space missions.

## LDPC codes (1962, revived 1996): sparse parity, message passing

**Low-Density Parity-Check** codes use a huge but *sparse* parity-check matrix,
visualized as a bipartite **Tanner graph** of variable and check nodes. Decoding
passes belief messages along the edges until they agree:

```mermaid
flowchart TB
  V1["bit 1"] --- C1["check A"]
  V2["bit 2"] --- C1
  V2 --- C2["check B"]
  V3["bit 3"] --- C2
  V4["bit 4"] --- C1
  V4 --- C2
```

LDPC is now everywhere: Wi-Fi 6, 5G data channels, DVB-S2 satellite, 10G
Ethernet, SSDs. With long blocks it sits within a fraction of a dB of capacity.

## Polar codes (2009): provably capacity-achieving

**Channel polarization** transforms many identical channels into a set that are
either nearly **perfect** or nearly **useless**; you send data only on the good
ones. Polar codes are the first **provably** capacity-achieving construction and
were chosen for 5G **control** channels.

The story across the decades is a march toward the Shannon limit -- each
generation shaves the gap (illustrative):

```plot
{"title": "Gap to the Shannon limit shrinks over the decades (illustrative)", "xLabel": "code generation", "yLabel": "gap to capacity (dB, illustrative)", "xRange": [1, 5], "yRange": [0, 9], "grid": true, "series": [{"points": [[1, 8], [2, 4], [3, 2], [4, 0.5], [5, 0.3]], "label": "Hamming -> conv -> turbo -> LDPC -> polar", "color": "#2563eb"}]}
```

```matlab
% 5G NR uses LDPC for data, polar for control
data_code    = "LDPC";
control_code = "polar";
```

```python
data_code = "LDPC"           # 5G NR data channels
control_code = "polar"       # 5G NR control channels
```

> **Practical insight:** there is no single "best" code -- LDPC wins on long data
> blocks, polar on short control messages, and a CRC often rides *inside* the
> polar decoder to help it pick the right path (CRC-aided list decoding).

**Next:** beating multipath with many narrow carriers -- OFDM.

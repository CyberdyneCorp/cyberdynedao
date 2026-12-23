# Bandwidth, latency & the bandwidth-delay product

Three numbers describe network performance, and people constantly conflate them:

- **Bandwidth** — capacity (bits/sec). The *width* of the pipe.
- **Latency (RTT)** — round-trip delay. The *length* of the pipe.
- **Throughput** — the rate you *actually* achieve, ≤ bandwidth.

The non-obvious result: on a reliable, windowed protocol like TCP, throughput is
capped by **window ÷ RTT**, not just bandwidth. To keep a fat, long pipe full you
must have enough data **in flight** — the **bandwidth-delay product (BDP)**:

$$ \text{BDP} = \text{bandwidth} \times \text{RTT}. $$

It's literally how many bits "fit in the pipe" at once. If your TCP window is
smaller than the BDP, you leave capacity idle no matter how fat the link — the
"**long fat network**" problem (satellite, transcontinental links). The fix:
**window scaling** (large windows).

Throughput rises with window size until it saturates the link, then flattens:

```plot
{"title": "Throughput rises with window, then saturates the link", "xLabel": "window size (× segments)", "yLabel": "throughput", "xRange": [0, 16], "yRange": [0, 9], "functions": [{"expr": "if(x < 8, x, 8)", "label": "min(window/RTT, bandwidth)", "color": "#2563eb"}]}
```

Practical upshot: to make a connection faster you might need **lower latency**
(move servers closer — CDNs), a **bigger window**, or **less loss** — not just a
bigger bandwidth number. "More Mbps" doesn't help a window- or latency-bound
transfer.

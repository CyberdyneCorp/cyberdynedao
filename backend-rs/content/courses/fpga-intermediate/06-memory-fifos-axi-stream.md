# Memory, FIFOs & AXI-Stream

Data on an FPGA lives in **block RAM**, and the workhorse structure built from it
is the **FIFO** - a first-in/first-out queue that absorbs rate mismatches and
safely crosses clock domains.

## Inferring memory, and the FIFO

A FIFO is BRAM plus a **write pointer** and a **read pointer** and a little logic
that reports **full** and **empty**. Two flavors:

- **Synchronous FIFO** - one clock; decouples bursty producers from steady
  consumers (elastic buffering).
- **Asynchronous FIFO** - separate write and read clocks; the canonical safe way
  to move a multi-bit stream across a clock domain (pointers crossed in **Gray
  code** through synchronizers).

```mermaid
flowchart LR
  PROD["producer (wr_clk)"] -->|wr_en, din| FIFO["FIFO (BRAM)"]
  FIFO -->|rd_en, dout| CONS["consumer (rd_clk)"]
  FIFO --> FULL["full"]
  FIFO --> EMPTY["empty"]
```

## Sizing a FIFO: handle the burst

A FIFO must be deep enough that it never overflows when the producer bursts faster
than the consumer drains. For a burst of length $B$ where the producer runs at
rate $r_p$ and consumer at $r_c$ (with $r_p > r_c$ during the burst), the needed
depth is roughly

$$D \ge B\left(1 - \frac{r_c}{r_p}\right).$$

```plot
{"title": "FIFO depth needed vs burst length (slide consumer/producer ratio)", "xLabel": "burst length B (words)", "yLabel": "minimum FIFO depth", "xRange": [0, 2000], "yRange": [0, 2000], "grid": true, "controls": [{"name": "ratio", "range": [0.1, 0.95], "value": 0.5, "label": "consumer/producer rate ratio"}], "functions": [{"expr": "x*(1 - ratio)", "label": "depth >= B(1 - rc/rp)"}]}
```

## AXI-Stream: the standard data-mover handshake

For streaming data between IP blocks, the industry standard is **AXI4-Stream**: a
simple **valid/ready handshake**. The source asserts `tvalid` when it has data;
the sink asserts `tready` when it can accept; a word transfers only on the cycle
where **both** are high. This backpressure is what makes a FIFO chain
self-throttling.

```systemverilog
// AXI-Stream skip-buffer style transfer: move a word only when both agree.
always_ff @(posedge clk) begin
  if (s_tvalid && s_tready) begin
    data <= s_tdata;             // accepted this cycle
  end
end
assign s_tready = !fifo_full;    // backpressure: stop when we cannot accept
```

```python
# Model an AXI-Stream FIFO over time: a bursty source, a steady sink.
import numpy as np
depth = 16
occ = 0
src = [3, 3, 3, 3, 0, 0, 1, 1, 4, 0, 0, 0]   # words offered per cycle
sink_rate = 2                                  # words drained per cycle
trace = []
for offered in src:
    space = depth - occ
    accepted = min(offered, space)             # tready backpressure
    occ += accepted
    occ -= min(sink_rate, occ)                 # consumer drains
    trace.append(occ)
print("occupancy:", trace, "max:", max(trace))
```

**Real use:** AXI-Stream connects the blocks of a video pipeline, a radio
receiver, and an ML dataflow accelerator; the async FIFO is how a 10 GbE MAC hands
packets to processing logic on a different clock.

**Next:** controlling the dataflow - FSMs and pipelining.

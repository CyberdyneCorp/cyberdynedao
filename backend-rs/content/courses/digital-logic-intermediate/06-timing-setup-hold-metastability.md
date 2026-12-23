# Timing, setup/hold & metastability

Flip-flops aren't instantaneous. For a register to capture data reliably, the
input must be **stable in a window around the clock edge**:

- **Setup time ($t_{su}$)** - data stable *before* the edge.
- **Hold time ($t_h$)** - data stable *after* the edge.
- **Clock-to-Q ($t_{cq}$)** - delay from edge to the output changing.

```plot
{"title": "Setup/hold: data must be stable around the clock edge at t=3", "xLabel": "time", "yLabel": "stacked", "xRange": [0, 6], "yRange": [-0.3, 3.6], "grid": true, "functions": [{"expr": "mod(floor(x), 2)", "label": "clk", "color": "#2563eb"}, {"expr": "2.2 + (x>1.2)*(x<4.4)", "label": "data (stable across the edge = OK)", "color": "#16a34a"}]}
```

The maximum clock frequency comes from the longest path between two registers:

$$T_{clk} \ge t_{cq} + t_{logic} + t_{su}.$$

Violate setup and you miss the edge; the design fails timing.

## Metastability and crossing clock domains

If data changes *right at* the edge (a setup/hold violation - unavoidable when a
signal comes from a **different clock domain** or an asynchronous button), the
flip-flop can go **metastable**: hover between 0 and 1 for an unpredictable time.

The fix is a **synchronizer** - two flip-flops in series on the destination
clock; the first may go metastable, but it almost always resolves before the
second samples it:

```systemverilog
// Two-flop synchronizer for a single async signal
always_ff @(posedge clk) {sync2, sync1} <= {sync1, async_in};
```

```vhdl
if rising_edge(clk) then sync1 <= async_in; sync2 <= sync1; end if;
```

> **Practical insight:** **every** signal crossing between clock domains needs a
> synchronizer (single bits) or an async FIFO / handshake (buses). Unsynchronised
> crossings are the #1 cause of intermittent, impossible-to-reproduce hardware
> bugs.

**Next:** verifying clocked designs with CocoTB.

# Static timing analysis: setup, hold & Fmax

A synchronous design works only if **every** signal that a flip-flop captures is
**stable** in a window around the clock edge. **Static timing analysis (STA)**
checks this for all paths, without simulating - it is the gate between "compiles"
and "actually runs."

## Setup and hold: the capture window

A flip-flop's data input must be steady:

- **Setup time** $t_{su}$ **before** the clock edge,
- **Hold time** $t_h$ **after** the clock edge.

Violate either and the flip-flop can go **metastable** (next lesson). The
**setup** constraint bounds the *slow* path; the **hold** constraint bounds the
*fast* path.

```mermaid
flowchart LR
  FFA["launch FF"] -->|combinational logic + routing| FFB["capture FF"]
  CLK["clock"] --> FFA
  CLK --> FFB
```

## The setup equation and Fmax

For a register-to-register path with clock period $T$, the data must arrive
before the next edge minus the setup time:

$$t_{cq} + t_{logic} + t_{route} + t_{su} \le T + t_{skew}.$$

The **slack** is whatever is left over; negative slack means a **timing
violation**. Rearranged, the fastest you can clock the design is set by its
**critical path** (the slowest register-to-register path):

$$F_{max} = \frac{1}{t_{cq} + t_{logic} + t_{route} + t_{su}}.$$

Slide the logic delay and watch $F_{max}$ fall - this is why deep logic kills
speed:

```plot
{"title": "Fmax vs combinational delay on the critical path (slide overhead)", "xLabel": "logic + routing delay (ns)", "yLabel": "Fmax (MHz)", "xRange": [0.5, 15], "yRange": [0, 700], "grid": true, "controls": [{"name": "ovh", "range": [0.3, 2], "value": 0.8, "label": "tcq + tsu overhead (ns)"}], "functions": [{"expr": "1000/(x + ovh)", "label": "Fmax = 1000/(tlogic + overhead)"}]}
```

## Timing closure

**Timing closure** is the iterative job of making all slack non-negative:

- **Pipeline** - split a long combinational path with registers (next datapath
  lesson) to shorten $t_{logic}$.
- **Retime / restructure** logic, balance the path.
- **Floorplan** to cut $t_{route}$, or relax the clock.

```systemverilog
// A long combinational chain - one big critical path, low Fmax.
always_comb sum = a + b + c + d + e + f;   // adder tree all in one cycle
```

```python
# Estimate Fmax from a path delay budget (all in nanoseconds).
t_cq, t_logic, t_route, t_su, t_skew = 0.4, 4.0, 1.5, 0.3, 0.1
T_min = t_cq + t_logic + t_route + t_su - t_skew
fmax_mhz = 1000.0 / T_min
print(f"min period {T_min:.2f} ns -> Fmax {fmax_mhz:.0f} MHz")
```

**Real use:** STA reports (Vivado `report_timing_summary`) are the daily
language of FPGA work - "WNS" (worst negative slack) tells you instantly whether
a build is safe to ship.

**Next:** where clocks come from and the danger of crossing between them.

# FSMs & datapath design: pipelining for Fmax

Most real designs are a **control path** (a finite state machine deciding *what*
to do) driving a **datapath** (the registers and arithmetic doing it). Getting
both right - and fast - is the core of RTL design.

## Coding a finite state machine

The clean, synthesizable pattern is **two (or three) processes**: one clocked
block for the **state register**, one combinational block for the **next-state**
logic and outputs.

```mermaid
stateDiagram-v2
  [*] --> IDLE
  IDLE --> LOAD: start
  LOAD --> RUN: loaded
  RUN --> DONE: count == 0
  DONE --> IDLE: ack
```

```systemverilog
typedef enum logic [1:0] {IDLE, LOAD, RUN, DONE} state_t;
state_t state, next;
always_ff @(posedge clk) state <= rst ? IDLE : next;   // state register
always_comb begin                                      // next-state logic
  next = state;
  unique case (state)
    IDLE: if (start)        next = LOAD;
    LOAD:                   next = RUN;
    RUN:  if (count == 0)   next = DONE;
    DONE: if (ack)          next = IDLE;
  endcase
end
```

## Pipelining: trade latency for throughput (and Fmax)

A long combinational datapath (say a multiply-add chain) is one big critical path
- low $F_{max}$. **Pipelining** inserts registers to break it into $N$ shorter
stages. The clock period drops to roughly the longest *stage*, so $F_{max}$ and
**throughput** rise, at the cost of $N$ cycles of **latency**.

For a path of delay $T_{path}$ split into $N$ balanced stages, each with register
overhead $t_{ovh}$:

$$F_{max}(N) = \frac{1}{\dfrac{T_{path}}{N} + t_{ovh}}.$$

Throughput rises with $N$ but with diminishing returns as the per-stage overhead
dominates. Slide the overhead:

```plot
{"title": "Pipelining raises Fmax with diminishing returns (slide overhead)", "xLabel": "pipeline stages N", "yLabel": "Fmax (MHz), path = 10 ns", "xRange": [1, 20], "yRange": [0, 1100], "grid": true, "controls": [{"name": "ovh", "range": [0.2, 2], "value": 0.6, "label": "register overhead per stage (ns)"}], "functions": [{"expr": "1000/(10/x + ovh)", "label": "Fmax(N)"}]}
```

After a point, adding stages just adds latency without raising the clock - the
overhead floor wins.

```python
# Find the pipeline depth where Fmax stops improving meaningfully.
T_path, t_ovh = 10.0, 0.6   # ns
for N in range(1, 13):
    fmax = 1000.0 / (T_path / N + t_ovh)
    print(f"N={N:2d}  Fmax={fmax:6.0f} MHz")
```

> **Practical insight:** pipelining is the single most common timing-closure move.
> A streaming pipeline still finishes one result *per clock* once full - the extra
> latency is paid only once.

**Real use:** an FFT core, a video filter, and a crypto engine are all deep
pipelines; pipelining a DSP datapath is what lets an FPGA sustain hundreds of
MHz on math a CPU would crawl through.

**Next:** connecting your logic to a processor - AXI and SoC FPGAs.

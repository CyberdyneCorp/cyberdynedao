# Sequential CMOS: latches, flip-flops & clocking

Combinational logic has no memory - its output depends only on the present
input. To **store state** you add feedback, and to keep a whole chip marching in
step you add a **clock**.

## Latches vs flip-flops

- A **latch** is **level-sensitive**: while the clock (enable) is high it is
  transparent (output follows input); when low it holds.
- A **flip-flop** is **edge-triggered**: it samples the input only at the clock
  **edge** (usually rising). Build one from two opposite-phase latches in
  series - a **master-slave** D flip-flop.

```mermaid
stateDiagram-v2
  [*] --> Hold
  Hold --> Sample: rising clock edge
  Sample --> Hold: capture D into Q
```

Edge-triggered flip-flops are the backbone of **synchronous design**: state
updates once per clock edge, which makes timing analysis tractable (next
course).

## Clocking and the clock period

Between two flip-flops sits combinational logic. The clock period $T$ must be
long enough for a signal to leave one flop, propagate through the logic, and
arrive before the next flop samples:

$$T \ge t_{cq} + t_{logic} + t_{setup}.$$

Slide the logic delay and see the minimum clock period (hence the maximum clock
frequency $f = 1/T$):

```plot
{"title": "Minimum clock period vs logic delay (tcq=0.1, tsetup=0.05 ns)", "xLabel": "logic delay (ns)", "yLabel": "min clock period T (ns)", "xRange": [0.1, 5], "yRange": [0, 6], "grid": true, "controls": [{"name": "margin", "range": [0, 1], "value": 0.2, "label": "extra timing margin (ns)"}], "functions": [{"expr": "x + 0.1 + 0.05 + margin", "label": "T_min"}]}
```

## Two languages, one D flip-flop

```systemverilog
module dff (input  logic clk, d,
            output logic q);
  always_ff @(posedge clk)   // edge-triggered: sample d on the rising edge
    q <= d;
endmodule
```

```python
class DFF:
    def __init__(self):
        self.q = 0

    def clock_edge(self, d: int) -> int:
        self.q = d  # capture on the (modeled) rising edge
        return self.q
```

> **Practical insight:** mixing latches and flops, or gating clocks carelessly,
> causes the hardest bugs in VLSI. Beginners stick to a single clock and
> edge-triggered flip-flops; that discipline is what makes static timing
> analysis possible.

**Next:** how a chip actually gets built - the design flow.

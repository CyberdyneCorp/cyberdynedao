# Pipelining: the 5-stage pipeline

Single-cycle CPUs waste time waiting for the slowest instruction. **Pipelining**
borrows the assembly-line idea: split instruction processing into stages and work
on several instructions at once, each in a different stage.

The classic RISC pipeline has **5 stages**:

| Stage | Name | Does |
|-------|------|------|
| IF | Fetch | read the instruction from memory |
| ID | Decode | decode + read registers |
| EX | Execute | ALU operation / address calc |
| MEM | Memory | load or store data |
| WB | Write-back | write the result to a register |

```mermaid
flowchart LR
  IF["IF"] --> ID["ID"] --> EX["EX"] --> MEM["MEM"] --> WB["WB"]
```

## Throughput vs latency

Pipelining does **not** make a single instruction faster -- its **latency** is
still 5 stages. What improves is **throughput**: once the pipe is full, one
instruction *completes* every cycle. With $N$ instructions and $k$ stages, time
is $N + k - 1$ cycles instead of $N \cdot k$. The speedup approaches $k$ for
large $N$:

$$\text{speedup} = \frac{N \cdot k}{N + k - 1} \xrightarrow[N \to \infty]{} k.$$

Slide the program length and watch speedup climb toward the stage count:

```plot
{"title": "Pipeline speedup vs program length (slide stage count k)", "xLabel": "number of instructions N", "yLabel": "speedup vs single-cycle", "xRange": [1, 100], "yRange": [0, 9], "grid": true, "controls": [{"name": "k", "range": [2, 8], "value": 5, "label": "pipeline stages k"}], "functions": [{"expr": "x*k/(x + k - 1)", "label": "speedup"}, {"expr": "k", "label": "ideal limit = k", "color": "#94a3b8"}]}
```

## Pipeline registers

Between every pair of stages sit **pipeline registers** (IF/ID, ID/EX, EX/MEM,
MEM/WB). They latch the partial results and control signals so each stage hands a
clean snapshot to the next on every clock edge -- the conveyor belts of the line.

The clock period now only has to cover the **slowest single stage**, not the
whole instruction, so the clock can run much faster.

In RTL a pipeline register is just a clocked latch with **stall** (hold) and
**flush** (insert a bubble) controls -- the hooks the hazard logic pulls:

```systemverilog
// One pipeline register (e.g. ID/EX). Carries a stage's bundle to the next.
module pipe_reg #(parameter int W = 64) (
    input  logic         clk, rst_n,
    input  logic         stall,   // hold the current value (freeze the stage)
    input  logic         flush,   // replace with a NOP bubble
    input  logic [W-1:0] d,
    output logic [W-1:0] q
);
  always_ff @(posedge clk or negedge rst_n) begin
    if      (!rst_n) q <= '0;
    else if (flush)  q <= '0;     // squash: inject a bubble
    else if (!stall) q <= d;      // advance; if stalled, q keeps its value
  end
endmodule
```

```c
/* Conceptually, three instructions overlap in flight:
   cycle:  1   2   3   4   5   6   7
   i1:     IF  ID  EX  MEM WB
   i2:         IF  ID  EX  MEM WB
   i3:             IF  ID  EX  MEM WB
*/
```

```python
# Model pipeline fill: cycles to finish N instructions with k stages
def pipe_cycles(N, k=5):
    return N + k - 1
def speedup(N, k=5):
    return (N * k) / pipe_cycles(N, k)
print(speedup(1), speedup(100))   # 1.0 ~ 4.81
```

> **Practical insight:** deeper pipelines (Intel's Pentium 4 reached ~20 stages)
> raise the clock but make each stall and misprediction cost more. There's a
> sweet spot -- modern cores sit around 12-20 stages.

**Next:** what stalls the line -- hazards.

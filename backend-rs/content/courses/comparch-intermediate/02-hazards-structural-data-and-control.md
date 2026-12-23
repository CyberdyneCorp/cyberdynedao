# Hazards: structural, data, and control

A pipeline is fast *only* when instructions flow without interference. A
**hazard** is anything that forces the pipeline to wait or do the wrong thing.
There are three kinds.

## Structural hazards

Two instructions need the **same hardware resource** in the same cycle (e.g. one
memory port for both a fetch and a load). Fix: duplicate the resource -- which is
exactly why CPUs use **split I-cache and D-cache** (the Harvard idea from the
Basics course).

## Data hazards

An instruction needs a result that an earlier, still-in-flight instruction hasn't
written back yet:

```c
add  t0, a0, a1    /* writes t0 in WB (cycle 5)   */
sub  t1, t0, a2    /* needs t0 in EX  (cycle 3!)  */
```

Two fixes:

- **Forwarding (bypassing)** -- route the ALU result *directly* from EX/MEM back
  into the next instruction's EX input, before write-back. Eliminates most data
  hazards with no stall.
- **Stall (bubble)** -- when forwarding can't help (a `lw` result isn't ready
  until after MEM), insert a no-op cycle. This is the **load-use hazard**, and it
  costs one bubble.

```mermaid
flowchart LR
  EX["EX (produces result)"] -->|forward| EX2["next instr EX"]
  MEM["MEM (load result)"] -->|1 stall, then forward| ID["dependent instr"]
```

Both fixes are tiny pieces of RTL. Forwarding is a mux that picks the freshest
copy of an operand; the load-use detector is a comparison that raises a stall:

```systemverilog
// Operand-A forwarding mux: prefer a newer in-flight result over the regfile.
always_comb begin
  unique case (forward_a)
    2'b10:   alu_a = ex_mem_result;   // from the EX/MEM stage (1 ahead)
    2'b01:   alu_a = mem_wb_result;   // from the MEM/WB stage (2 ahead)
    default: alu_a = id_ex_rs1_val;   // no hazard: use the register file
  endcase
end

// Load-use hazard: a load in EX whose dest feeds the next instruction must
// stall the pipe for one cycle (forwarding alone can't beat the memory latency).
assign load_use_stall = id_ex_mem_read &&
       ((id_ex_rd == if_id_rs1) || (id_ex_rd == if_id_rs2));
```

## Control hazards

A **branch** isn't resolved until a later stage, but the pipeline has already
fetched the instructions *after* it -- which may be wrong. Handling:

- **Stall** until the branch resolves (simplest, slowest).
- **Predict** the branch and speculatively fetch; squash if wrong (next course).
- **Delay slot** -- the MIPS trick: always execute the instruction after a branch.

## The cost of stalls

Stalls inflate the effective cycles-per-instruction. If a fraction $f$ of
instructions stall for $p$ penalty cycles, $\text{CPI} = 1 + f \cdot p$. Slide
the branch frequency and the penalty:

```plot
{"title": "Effective CPI vs stall fraction (slide branch penalty)", "xLabel": "fraction of stalling instructions f", "yLabel": "effective CPI", "xRange": [0, 0.5], "yRange": [1, 3], "grid": true, "controls": [{"name": "p", "range": [1, 4], "value": 2, "label": "penalty cycles per stall"}], "functions": [{"expr": "1 + x*p", "label": "CPI = 1 + f*p"}]}
```

```python
# Model effective CPI from stalls
def cpi(stall_fraction, penalty):
    return 1 + stall_fraction * penalty
print(cpi(0.20, 2))   # 1.4
```

> **Practical insight:** forwarding makes most arithmetic dependencies free, so
> compilers focus on **scheduling around load-use stalls and branches** -- moving
> independent work in between to fill the gaps.

**Next:** the memory wall and how caches hide it.

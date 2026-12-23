# The datapath and a single-cycle CPU

An ISA is a promise; the **datapath** is the hardware that keeps it. A
single-cycle CPU does one whole instruction every clock tick by routing bits
through a fixed set of blocks.

## The building blocks

- **Program counter (PC)** -- holds the address of the next instruction.
- **Register file** -- the 32 registers, with two read ports and one write port.
- **ALU** -- the arithmetic/logic unit: add, sub, and, or, compare, shift.
- **Memory** -- instruction memory (fetch) and data memory (load/store).
- **Control unit** -- decodes the opcode into the **control signals** that steer
  multiplexers and enable writes.

## Fetch-decode-execute

Every instruction walks the same cycle:

```mermaid
flowchart LR
  PC["PC"] --> IF["fetch instruction"]
  IF --> ID["decode + read registers"]
  ID --> EX["ALU execute"]
  EX --> MEM["memory access"]
  MEM --> WB["write back to register"]
  WB --> PC
```

## Control signals steer the datapath

The opcode picks the signals. For a load (`lw`): `ALUSrc=1` (use the immediate),
`MemRead=1`, `MemtoReg=1` (write the loaded value), `RegWrite=1`. For an add, the
ALU output goes straight back, memory is idle. One decode table drives the whole
machine.

## The single-cycle trade-off

Clock period must cover the **slowest** instruction's whole path (typically a
load: fetch + decode + ALU + memory + write). That wastes time on quick
instructions. Slide the load fraction and see why a single fixed period is
inefficient -- the average useful work per cycle drops as slow instructions
dominate:

```plot
{"title": "Single-cycle waste: clock fixed to the slowest path", "xLabel": "fraction of loads p", "yLabel": "relative work done per cycle", "xRange": [0, 1], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "ratio", "range": [1, 5], "value": 4, "label": "load path / add path ratio"}], "functions": [{"expr": "1/(1 + p*(ratio-1))", "label": "useful work per fixed cycle"}]}
```

```c
/* Conceptually, one instruction = one trip through the datapath */
int32_t alu(int32_t a, int32_t b, int op) {
    switch (op) {
        case 0: return a + b;   /* add */
        case 1: return a - b;   /* sub */
        case 2: return a & b;   /* and */
        case 3: return a | b;   /* or  */
    }
    return 0;
}
```

```python
# Python model of the ALU + control for one instruction
def alu(a, b, op):
    return {0: a + b, 1: a - b, 2: a & b, 3: a | b}[op]

print(alu(7, 5, 0), alu(7, 5, 1))   # 12 2
```

The same ALU as **synthesizable RTL** -- a combinational block selected by `op`,
plus the `zero` flag the branch logic needs. This is what the silicon actually is:

```systemverilog
// Combinational ALU: output follows the inputs, no clock involved.
module alu #(parameter int W = 32) (
    input  logic [W-1:0] a, b,
    input  logic [1:0]   op,
    output logic [W-1:0] y,
    output logic         zero
);
  always_comb begin
    unique case (op)
      2'b00: y = a + b;   // add
      2'b01: y = a - b;   // sub
      2'b10: y = a & b;   // and
      2'b11: y = a | b;   // or
    endcase
  end
  assign zero = (y == '0);   // 1 when the result is zero (used by beq)
endmodule
```

**Next:** where instructions and data live -- the memory hierarchy.

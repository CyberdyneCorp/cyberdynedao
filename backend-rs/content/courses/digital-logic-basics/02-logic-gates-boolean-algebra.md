# Logic gates & Boolean algebra

A **logic gate** computes a Boolean function of its inputs. Seven you must know:

| Gate | Symbol | Output is 1 when... |
|------|--------|---------------------|
| AND | $A \cdot B$ | both inputs are 1 |
| OR | $A + B$ | at least one input is 1 |
| NOT | $\overline{A}$ | input is 0 |
| NAND | $\overline{A \cdot B}$ | NOT(AND) |
| NOR | $\overline{A + B}$ | NOT(OR) |
| XOR | $A \oplus B$ | inputs differ |
| XNOR | $\overline{A \oplus B}$ | inputs match |

```mermaid
flowchart LR
  A[A] --> AND[AND]
  B[B] --> AND
  AND --> Y["Y = A . B"]
```

## The laws that let you simplify

Boolean algebra has rules just like ordinary algebra, plus a famous one:

$$\overline{A \cdot B} = \overline{A} + \overline{B}, \qquad \overline{A + B} = \overline{A} \cdot \overline{B}.$$

That's **De Morgan's theorem** - it turns ANDs into ORs (and is why you can build
*any* circuit). In fact **NAND** (and NOR) are **universal**: every other gate is
some arrangement of NANDs, which is why silicon is full of them.

## Your first HDL: a gate in both languages

```systemverilog
// SystemVerilog
module and_gate(input logic a, b, output logic y);
  assign y = a & b;          // continuous assignment
endmodule
```

```vhdl
-- VHDL
library ieee; use ieee.std_logic_1164.all;
entity and_gate is
  port (a, b : in  std_logic;
        y    : out std_logic);
end entity;
architecture rtl of and_gate is
begin
  y <= a and b;              -- concurrent signal assignment
end architecture;
```

Same circuit, two dialects: SystemVerilog's `module`/`assign`/`&` vs. VHDL's
`entity`+`architecture`/`<=`/`and`. You'll see this pairing all track long.

**Next:** wiring gates into useful circuits - combinational logic.

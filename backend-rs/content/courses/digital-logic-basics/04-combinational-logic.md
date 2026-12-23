# Combinational logic

**Combinational** logic has **no memory**: the outputs depend only on the
*current* inputs (no clock). Any truth table becomes a circuit.

## From truth table to gates

Write the **sum of products (SOP)**: OR together one AND term per row where the
output is 1. A 1-bit majority ("2 of 3 inputs high") is

$$Y = A\cdot B + A\cdot C + B\cdot C.$$

Tools (and **Karnaugh maps**) then minimise it to fewer gates.

## The workhorses: mux, decoder, encoder

A **multiplexer** selects one of several inputs with a select line - the most
common building block in all of hardware:

```mermaid
flowchart LR
  D0[d0] --> MUX{{"MUX (sel)"}}
  D1[d1] --> MUX
  SEL[sel] --> MUX
  MUX --> Y["y = sel ? d1 : d0"]
```

```systemverilog
// SystemVerilog: a 2:1 mux, two idiomatic styles
module mux2(input logic d0, d1, sel, output logic y);
  assign y = sel ? d1 : d0;          // conditional operator
  // or, for bigger logic:
  // always_comb begin
  //   case (sel) 1'b0: y = d0; default: y = d1; endcase
  // end
endmodule
```

```vhdl
-- VHDL: the same 2:1 mux
architecture rtl of mux2 is
begin
  y <= d1 when sel = '1' else d0;    -- conditional assignment
  -- or: with sel select  y <= d0 when '0', d1 when others;
end architecture;
```

> **Practical insight:** describe combinational logic with SystemVerilog's
> `always_comb` (or VHDL's `process(all)`) and assign **every** output in
> **every** branch - a missing assignment infers an unwanted **latch**, the
> classic beginner bug.

**Next:** the structure of an HDL design - modules, entities, and ports.

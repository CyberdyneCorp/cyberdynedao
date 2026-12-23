# Combinational logic: assign and always_comb

**Combinational** logic has no memory: the outputs are a pure function of the
current inputs. In SystemVerilog you write it with continuous `assign` statements
or an `always_comb` block.

## assign for simple expressions

```systemverilog
module adder #(parameter int W = 8) (
    input  logic [W-1:0] a, b,
    input  logic         cin,
    output logic [W-1:0] sum,
    output logic         cout
);
  assign {cout, sum} = a + b + cin;   // concatenation captures the carry-out
endmodule
```

## always_comb for case/if logic

`always_comb` is for multi-way logic. The golden rule: **assign every output on
every path**, or you accidentally describe a latch (memory you did not want).

```systemverilog
// A 4-function ALU. `unique case` tells the tool the cases are exclusive.
module alu4 #(parameter int W = 8) (
    input  logic [W-1:0] a, b,
    input  logic [1:0]   op,
    output logic [W-1:0] y
);
  always_comb begin
    unique case (op)
      2'b00: y = a + b;
      2'b01: y = a - b;
      2'b10: y = a & b;
      2'b11: y = a | b;
    endcase
  end
endmodule
```

## Wider logic is slower

Combinational delay grows with the circuit. A **ripple-carry** adder's carry must
propagate through every bit, so delay grows *linearly* with width; a
**carry-lookahead** adder spends area to make it grow *logarithmically*. That
trade-off is why wide adders are not free:

```plot
{"title": "Adder delay vs width: ripple-carry vs lookahead", "xLabel": "operand width (bits)", "yLabel": "relative gate delay", "xRange": [1, 32], "yRange": [0, 66], "grid": true, "functions": [{"expr": "2*x", "label": "ripple-carry (linear)", "color": "#dc2626"}, {"expr": "6*log2(x+1)", "label": "carry-lookahead (log)", "color": "#2563eb"}]}
```

> **Latch trap:** if an `always_comb` `if` has no `else` and you read the output
> elsewhere, the tool infers a latch and warns. Always provide a default.

**Next:** the bits themselves -- vectors and number formats.

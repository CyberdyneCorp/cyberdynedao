# An ALU with status flags

The **ALU** computes; the **flags** summarize the result so branches and
condition codes can act on it. The four classic flags are **Zero**, **Carry**,
**Negative**, and **oVerflow**.

```systemverilog
module alu #(parameter int W = 32) (
    input  logic [W-1:0] a, b,
    input  logic [2:0]   op,           // 000 add, 001 sub, 010 and, 011 or, 100 slt
    output logic [W-1:0] y,
    output logic         zero, carry, negative, overflow
);
  logic [W:0] add_ext;   // one extra bit captures carry-out
  logic [W:0] sub_ext;

  always_comb begin
    add_ext = {1'b0, a} + {1'b0, b};
    sub_ext = {1'b0, a} - {1'b0, b};
    carry   = 1'b0;
    unique case (op)
      3'b000: begin y = add_ext[W-1:0]; carry = add_ext[W]; end
      3'b001: begin y = sub_ext[W-1:0]; carry = sub_ext[W]; end
      3'b010:       y = a & b;
      3'b011:       y = a | b;
      3'b100:       y = ($signed(a) < $signed(b)) ? 1 : 0;  // set-less-than
      default:      y = '0;
    endcase
  end

  assign zero     = (y == '0);
  assign negative = y[W-1];
  // Signed overflow on add: operands same sign, result differs.
  assign overflow = (op == 3'b000) & (a[W-1] == b[W-1]) & (y[W-1] != a[W-1]);
endmodule
```

## Flag meanings

| Flag | Set when | Used by |
|------|----------|---------|
| Zero (Z) | result is all zeros | `beq` / `bne` |
| Carry (C) | unsigned add overflows / sub borrows | unsigned compares, multi-word add |
| Negative (N) | top bit of result is 1 | signed compares |
| oVerflow (V) | signed result wrapped | signed compares, trap-on-overflow |

> **Carry vs overflow:** carry is the *unsigned* out-of-range signal; overflow is
> the *signed* one. `1111_1111 + 1` sets carry (unsigned wrap) but not overflow
> (signed -1 + 1 = 0 is fine). Different flags for different number worlds.

**Next:** where the data lives -- inferring RAM and ROM.

# Datapaths & arithmetic

A **datapath** is the part of a design that *moves and transforms* data -
adders, multipliers, ALUs, registers - while an FSM (the **control path**) tells
it what to do when.

## Adders: the speed/area trade-off

A **full adder** sums two bits and a carry. Chain $N$ of them and you get a
**ripple-carry adder** - simple, but the carry ripples through all $N$ stages, so
delay grows with $N$. A **carry-lookahead adder** computes carries in parallel:

$$g_i = a_i b_i \;(\text{generate}), \qquad p_i = a_i \oplus b_i \;(\text{propagate}), \qquad c_{i+1} = g_i + p_i c_i.$$

```mermaid
flowchart LR
  A[a, b] --> ALU["ALU (add/sub/and/or/...)"]
  OP[op] --> ALU
  ALU --> R["result"]
  ALU --> FLAGS["flags: zero, carry, overflow"]
```

```systemverilog
// SystemVerilog: an adder that exposes the carry out
module adder #(parameter int W = 8)
  (input logic [W-1:0] a, b, input logic cin,
   output logic [W-1:0] sum, output logic cout);
  assign {cout, sum} = a + b + cin;     // synthesis picks the adder structure
endmodule
```

```vhdl
sum_ext <= ('0' & a) + ('0' & b) + cin;   -- W+1 bits to capture carry
sum  <= sum_ext(W-1 downto 0);
cout <= sum_ext(W);
```

## Pipelining: throughput vs. latency

Split a long combinational path with registers and you can clock it **faster** -
each stage does less work per cycle. A multiply that took one slow cycle becomes
3 fast pipeline stages: same latency in nanoseconds, but a result **every**
cycle once the pipe is full. This is how DSP blocks and CPUs hit high clock
rates.

> **Practical insight:** let the synthesizer build adders/multipliers from
> `+`/`*` - it knows the target's fast-carry chains and DSP blocks far better
> than hand-drawn gates. Describe *intent*, not structure.

**Next:** the language features that make big designs manageable.

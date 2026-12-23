# Arithmetic & datapath in VLSI

The **datapath** is the part of a chip that does arithmetic - adders,
multipliers, shifters, comparators - arranged in regular, bit-sliced columns.
Datapath design is a constant trade of **area** against **delay** against
**power**.

## Adders: the ripple-carry vs the fast adder

A **ripple-carry adder** chains full adders; the carry ripples from bit 0 to bit
$n-1$, so its delay grows **linearly** with width $n$. Simple and small, but slow
for wide words.

A **carry-lookahead** (or carry-select, or prefix) adder computes carries in
parallel, cutting delay to roughly **logarithmic** in $n$ - at the cost of more
area. Compare the delay scaling:

```plot
{"title": "Adder delay vs word width: ripple (linear) vs lookahead (log)", "xLabel": "word width n (bits)", "yLabel": "delay (gate delays)", "xRange": [1, 64], "yRange": [0, 70], "grid": true, "functions": [{"expr": "x", "label": "ripple-carry (~n)", "color": "#dc2626"}, {"expr": "4*log2(x) + 2", "label": "carry-lookahead (~log n)", "color": "#2563eb"}]}
```

## Multipliers

A multiplier forms partial products and sums them. An **array multiplier** is a
regular grid (easy to lay out, $O(n)$ delay); a **Wallace/Dadda tree** reduces
the partial products in $O(\log n)$ using carry-save adders, then a final fast
adder. Booth encoding halves the number of partial products. Multipliers are
often the largest, hottest blocks in a DSP or CPU - which is why much of
machine-learning hardware is "just" arrays of small multipliers.

## Layout tradeoffs

Datapaths are laid out as **bit-sliced** regular arrays so wiring is short and
repeatable; control logic is synthesized as random logic. The choice of adder or
multiplier architecture is a direct **area-delay-power** trade: a faster adder
costs area and (usually) power.

```systemverilog
// Let synthesis pick the adder architecture from your timing constraint.
module add16 (input  logic [15:0] a, b,
              input  logic        cin,
              output logic [15:0] sum,
              output logic        cout);
  assign {cout, sum} = a + b + cin;   // tool maps to ripple/CLA per timing
endmodule
```

```python
def ripple_carry_delay(n: int, fa_delay: float = 1.0) -> float:
    return n * fa_delay  # carry ripples bit by bit -> O(n)
```

> **Practical insight:** never hand-build a generic adder - write `a + b` and let
> synthesis choose the architecture to meet timing. Hand-craft only the special
> blocks (a 1024-bit multiplier, a crypto unit) where the tool needs help.

**Next:** where the bits live - memory.

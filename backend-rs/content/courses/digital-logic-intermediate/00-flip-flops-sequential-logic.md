# Flip-flops & sequential logic

**Sequential** logic *remembers*: its outputs depend on inputs **and** on stored
state. The storage element is the **flip-flop** - and the **clock** decides when
it updates. An **edge-triggered D flip-flop** copies its input `d` to its output
`q` on each rising clock edge, and holds it the rest of the time.

```plot
{"title": "D flip-flop: q captures d on each rising clock edge", "xLabel": "time", "yLabel": "stacked signals", "xRange": [0, 6], "yRange": [-0.3, 5], "grid": true, "functions": [{"expr": "mod(floor(x), 2)", "label": "clk", "color": "#2563eb"}, {"expr": "2.2 + mod(floor((x+0.4)/1.7), 2)", "label": "d (input)", "color": "#16a34a"}, {"expr": "4.4 + mod(floor((x-0.6)/1.7), 2)", "label": "q (output, delayed)", "color": "#dc2626"}]}
```

The clock (bottom) ticks; `q` (top) follows `d` (middle) but only **changes at
clock edges** - that one-clock memory is the basis of all synchronous design.

## The D flip-flop in both HDLs

```systemverilog
// SystemVerilog: always_ff is the synthesis-friendly clocked block
module dff(input logic clk, rst_n, d, output logic q);
  always_ff @(posedge clk or negedge rst_n)
    if (!rst_n) q <= 1'b0;       // async active-low reset
    else        q <= d;          // nonblocking <= for registers
endmodule
```

```vhdl
library ieee; use ieee.std_logic_1164.all;
entity dff is
  port (clk, rst_n, d : in std_logic; q : out std_logic);
end entity;
architecture rtl of dff is
begin
  process (clk, rst_n) begin
    if rst_n = '0' then     q <= '0';        -- async reset
    elsif rising_edge(clk) then q <= d;      -- capture on rising edge
    end if;
  end process;
end architecture;
```

> **Practical insight:** use **nonblocking** `<=` in clocked SystemVerilog blocks
> (and `<=` in VHDL processes) for registers, and blocking `=` only in
> `always_comb`. Mixing them is the source of countless simulation-vs-synthesis
> mismatches. Flavours of flip-flop (T, JK) all reduce to a D-FF plus logic.

**Next:** wiring flip-flops into registers, counters, and shift registers.

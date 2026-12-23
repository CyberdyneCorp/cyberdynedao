# HDL fundamentals: SystemVerilog & VHDL

An HDL **describes hardware**, it doesn't run like a program - the synthesizer
turns it into gates and wires. The two industry standards:

| | SystemVerilog | VHDL |
|--|---------------|------|
| Origin | Verilog (1984) -> SV (2005) | US DoD (1983) |
| Design unit | `module` ... `endmodule` | `entity` + `architecture` |
| Wire type | `logic` (4-state) | `std_logic` |
| Assign | `assign` / `<=` / `=` | `<=` (signals) |
| Style | C-like, terse | Ada-like, verbose, strongly typed |
| Common in | US, semiconductors, verification | Europe, defense, aerospace |

## The same block, side by side: a 4-bit 2:1 mux

```systemverilog
module mux4 #(parameter int W = 4) (
  input  logic [W-1:0] d0, d1,
  input  logic         sel,
  output logic [W-1:0] y
);
  assign y = sel ? d1 : d0;
endmodule
```

```vhdl
library ieee; use ieee.std_logic_1164.all;
entity mux4 is
  generic (W : integer := 4);
  port (d0, d1 : in  std_logic_vector(W-1 downto 0);
        sel    : in  std_logic;
        y      : out std_logic_vector(W-1 downto 0));
end entity;
architecture rtl of mux4 is
begin
  y <= d1 when sel = '1' else d0;
end architecture;
```

Note the parallels: SV **`parameter`** = VHDL **`generic`**; SV
**`logic [W-1:0]`** = VHDL **`std_logic_vector(W-1 downto 0)`**. Master one and
the other reads easily.

## Why std_logic has nine values

VHDL's `std_logic` isn't just 0/1 - it includes `'Z'` (high-impedance, for
tri-state buses), `'X'` (unknown/contention), `'U'` (uninitialised), and more.
SystemVerilog's `logic` is **4-state** (0, 1, X, Z). These extra values are how
simulators flag real bugs like two drivers fighting over one wire.

> **Practical insight:** keep your design **synthesizable** - a clean subset of
> the language maps to gates. Much of the language exists for *testbenches*,
> which never become hardware.

**Next:** checking your design works - CocoTB.

# Advanced SystemVerilog & VHDL

Real designs are big, so both languages give you tools to **parameterise** and
**organise**.

## Parameterised, reusable modules

```systemverilog
// SystemVerilog: parameters + a generate loop instantiating W stages
module reg_file #(parameter int W = 32, parameter int N = 16) (
  input  logic clk,
  input  logic [$clog2(N)-1:0] waddr, raddr,
  input  logic we,
  input  logic [W-1:0] wdata,
  output logic [W-1:0] rdata
);
  logic [W-1:0] mem [N];
  always_ff @(posedge clk) if (we) mem[waddr] <= wdata;
  assign rdata = mem[raddr];
endmodule
```

```vhdl
-- VHDL: generics + an array type
entity reg_file is
  generic (W : integer := 32; N : integer := 16);
  port (clk : in std_logic; we : in std_logic;
        waddr, raddr : in integer range 0 to N-1;
        wdata : in std_logic_vector(W-1 downto 0);
        rdata : out std_logic_vector(W-1 downto 0));
end entity;
```

## The features worth knowing

| Need | SystemVerilog | VHDL |
|------|---------------|------|
| Compile-time constant | `parameter` | `generic` |
| Group of signals | `struct` / `interface` | `record` |
| Reusable defs | `package` | `package` |
| Repeated hardware | `generate` / `for` | `for ... generate` |
| Bundle a bus + protocol | **`interface`** (+ modports) | records + procedures |

SystemVerilog **interfaces** are a standout: bundle a whole bus (data, valid,
ready, ...) into one connection, cutting port lists from dozens of wires to one.

> **Practical insight:** stay inside the **synthesizable subset**. `always_comb`,
> `always_ff`, `generate`, parameters and structs synthesize; `initial` blocks,
> `#delays`, `class`, dynamic arrays and `fork/join` are **simulation-only** -
> great for testbenches, invalid for hardware.

**Next:** storing lots of data - memories and FIFOs.

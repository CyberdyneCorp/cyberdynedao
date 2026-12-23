# Interfaces, packages, and structs

As designs grow, port lists explode and constants drift out of sync. Three
SystemVerilog features keep large RTL maintainable.

## packages share types and constants

```systemverilog
package cpu_pkg;
  parameter int XLEN = 32;
  typedef enum logic [2:0] {ALU_ADD, ALU_SUB, ALU_AND, ALU_OR, ALU_SLT} alu_op_e;
  typedef struct packed {
    logic [XLEN-1:0] pc;
    logic [XLEN-1:0] instr;
  } if_id_t;                 // a whole pipeline bundle as one type
endpackage
```

Import it where needed: `import cpu_pkg::*;` -- now every module agrees on `XLEN`
and the opcode encoding.

## packed structs bundle related signals

A `packed` struct is just a vector with named fields -- you can pass it through a
single pipeline register instead of a dozen loose wires:

```systemverilog
import cpu_pkg::*;
if_id_t if_id_d, if_id_q;
assign if_id_d = '{pc: pc_next, instr: imem_data};
// ...register the whole bundle in one always_ff...
```

## interfaces bundle a bus + its protocol

```systemverilog
interface mem_if #(parameter int W = 32) (input logic clk);
  logic        req, gnt;
  logic [W-1:0] addr, wdata, rdata;
  modport master (output req, addr, wdata, input gnt, rdata, clk);
  modport slave  (input  req, addr, wdata, output gnt, rdata);
endinterface
```

A module takes `mem_if.master bus` as one port instead of five, and the `modport`
documents which side drives what.

```mermaid
flowchart LR
  CORE["CPU core (master)"] -->|mem_if| BUS["interconnect"]
  BUS -->|mem_if| MEM["memory (slave)"]
```

> **Why it matters:** a packed struct or interface changes the bus in *one* place.
> Loose port lists drift; typed bundles are checked by the compiler.

**Next:** prove it works -- verification.

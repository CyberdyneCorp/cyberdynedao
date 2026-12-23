# Finite state machines in SystemVerilog

A **finite-state machine (FSM)** is a controller: it holds a *state*, and on each
clock it decides the next state and the outputs from the state and inputs. FSMs
drive everything from traffic lights to a CPU's control unit.

## The two-process style

The cleanest, most portable pattern splits the FSM into a **sequential** block (the
state register) and a **combinational** block (next-state + output logic):

```systemverilog
module seq_detect (              // detects the bit sequence 1-0-1 on `din`
    input  logic clk, rst_n, din,
    output logic found
);
  typedef enum logic [1:0] {S0, S1, S10, S101} state_t;
  state_t state, next;

  // 1) sequential: hold the state
  always_ff @(posedge clk or negedge rst_n)
    if (!rst_n) state <= S0;
    else        state <= next;

  // 2) combinational: next-state logic (every path assigns `next`)
  always_comb begin
    next = state;
    unique case (state)
      S0:   next = din ? S1  : S0;
      S1:   next = din ? S1  : S10;
      S10:  next = din ? S101: S0;
      S101: next = din ? S1  : S10;
    endcase
  end

  // Moore output: a function of state only
  assign found = (state == S101);
endmodule
```

## State diagram

```mermaid
stateDiagram-v2
  [*] --> S0
  S0 --> S1: din=1
  S0 --> S0: din=0
  S1 --> S1: din=1
  S1 --> S10: din=0
  S10 --> S101: din=1
  S10 --> S0: din=0
  S101 --> S1: din=1
  S101 --> S10: din=0
```

## Moore vs Mealy

- **Moore** -- outputs depend on *state only*. Glitch-free, one cycle of latency.
- **Mealy** -- outputs depend on state *and inputs*. Fewer states, but outputs can
  change mid-cycle. Use Moore unless you need the lower latency.

> **Why `enum`:** naming states with a `typedef enum` makes waveforms readable
> (you see `S101`, not `2'b11`) and lets the tool check you never assign an
> illegal state.

**Next:** the CPU's scratchpad -- the register file.

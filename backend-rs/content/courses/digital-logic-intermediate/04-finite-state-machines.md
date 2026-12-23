# Finite State Machines

A **finite state machine (FSM)** is sequential logic organised around a set of
named **states** and the **transitions** between them. It's how you describe
controllers, protocols, and any "do this, then that" behaviour.

```mermaid
stateDiagram-v2
  [*] --> RED
  RED --> GREEN: timer
  GREEN --> YELLOW: timer
  YELLOW --> RED: timer
```

Two flavours:

- **Moore** - outputs depend **only on the current state** (glitch-free, one
  clock late). A traffic light is naturally Moore.
- **Mealy** - outputs depend on **state and inputs** (faster reaction, fewer
  states, but can glitch).

## The "three-block" FSM (the idiom every shop uses)

State register (clocked) + next-state logic (combinational) + output logic:

```systemverilog
module traffic(input logic clk, rst_n, timer, output logic [1:0] light);
  typedef enum logic [1:0] {RED, GREEN, YELLOW} state_t;
  state_t state, next;

  always_ff @(posedge clk or negedge rst_n)        // 1) state register
    if (!rst_n) state <= RED; else state <= next;

  always_comb begin                                // 2) next-state logic
    next = state;
    case (state)
      RED:    if (timer) next = GREEN;
      GREEN:  if (timer) next = YELLOW;
      YELLOW: if (timer) next = RED;
    endcase
  end

  assign light = state;                            // 3) Moore output
endmodule
```

```vhdl
architecture rtl of traffic is
  type state_t is (RED, GREEN, YELLOW);
  signal state, next : state_t;
begin
  process (clk, rst_n) begin                       -- state register
    if rst_n = '0' then state <= RED;
    elsif rising_edge(clk) then state <= next; end if;
  end process;

  process (all) begin                              -- next-state logic
    next <= state;
    case state is
      when RED    => if timer = '1' then next <= GREEN;  end if;
      when GREEN  => if timer = '1' then next <= YELLOW; end if;
      when YELLOW => if timer = '1' then next <= RED;    end if;
    end case;
  end process;
end architecture;
```

> **Practical insight:** use an **enum** (SV) / **enumerated type** (VHDL) for
> states, not raw numbers - the synthesizer picks an efficient encoding
> (binary, one-hot) and your waveforms show readable state *names*.

**Next:** the physics that constrains all of this - timing.

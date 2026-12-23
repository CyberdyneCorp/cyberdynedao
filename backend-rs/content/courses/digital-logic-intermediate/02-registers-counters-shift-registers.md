# Registers, counters & shift registers

Group $N$ flip-flops on a common clock and you get an **$N$-bit register**. Add
a little logic and you get the two most useful sequential blocks.

## Counters

A binary **counter** increments each clock. Watch how each bit toggles **half as
often** as the one below it - that's binary counting made visible:

```plot
{"title": "3-bit binary counter (each bit toggles half as often)", "xLabel": "clock ticks", "yLabel": "bits (stacked)", "xRange": [0, 8], "yRange": [-0.3, 6], "grid": true, "animate": {"param": "t", "range": [0, 8], "label": "tick"}, "functions": [{"expr": "mod(floor(x), 2)", "label": "bit0 (LSB)", "color": "#2563eb"}, {"expr": "2.2 + mod(floor(x/2), 2)", "label": "bit1", "color": "#16a34a"}, {"expr": "4.4 + mod(floor(x/4), 2)", "label": "bit2 (MSB)", "color": "#dc2626"}], "points": [{"xExpr": "t", "yExpr": "mod(floor(t), 2)", "color": "#1e3a8a", "size": 6, "trail": true}]}
```

```systemverilog
module counter #(parameter int W = 8)
  (input logic clk, rst_n, en, output logic [W-1:0] count);
  always_ff @(posedge clk or negedge rst_n)
    if (!rst_n)   count <= '0;
    else if (en)  count <= count + 1'b1;
endmodule
```

```vhdl
architecture rtl of counter is
  signal cnt : unsigned(W-1 downto 0);
begin
  process (clk, rst_n) begin
    if rst_n = '0' then            cnt <= (others => '0');
    elsif rising_edge(clk) then
      if en = '1' then             cnt <= cnt + 1;
      end if;
    end if;
  end process;
  count <= std_logic_vector(cnt);
end architecture;
```

## Shift registers

A **shift register** moves bits along one position per clock - the heart of
serial links (UART, SPI), delay lines, and LFSRs:

```systemverilog
always_ff @(posedge clk) q <= {q[W-2:0], serial_in};   // shift left
```

```vhdl
if rising_edge(clk) then q <= q(W-2 downto 0) & serial_in; end if;
```

> **Practical insight:** prefer a synchronous counter (all FFs on one clock
> edge) over a **ripple** counter (each FF clocks the next). Ripple counters are
> tempting but accumulate delay and cause glitches - synchronous design is the
> rule for a reason.

**Next:** giving a circuit a plan - finite state machines.

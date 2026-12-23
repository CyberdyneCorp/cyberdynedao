# Low-power design: DVFS, clock gating, multi-Vt & power domains

Power, not transistors, is the limiter on modern chips ("the power wall"). A
whole discipline exists to spend energy only where and when it is needed.

## DVFS - dynamic voltage and frequency scaling

Because $P_{dyn} = \alpha C V_{DD}^2 f$ and a lower voltage also forces a lower
$f$, running slower at a lower voltage saves power **cubically** for a given task
spread out in time. DVFS picks an operating point per workload: a phone races to
finish, then drops to a low-voltage idle. Slide the voltage/frequency operating
point:

```plot
{"title": "DVFS: power vs operating point (lower V and f save big)", "xLabel": "relative frequency f", "yLabel": "power (relative)", "xRange": [0.3, 1], "yRange": [0, 12], "grid": true, "controls": [{"name": "vmin", "range": [0.6, 1], "value": 0.7, "label": "min voltage floor"}], "functions": [{"expr": "10*x*(vmin + (1 - vmin)*x)^2", "label": "P ~ f * V(f)^2"}]}
```

(Voltage scales roughly with frequency, so power falls faster than linearly.)

## Clock gating

The clock network itself is one of the biggest dynamic-power consumers because it
toggles every cycle, everywhere. **Clock gating** shuts off the clock to idle
registers, eliminating their switching power. Synthesis inserts integrated
clock-gating cells automatically when it sees an enable.

## Multi-Vt

Foundries offer cells at several **threshold voltages**:

- **Low-Vt (LVT)** - fast but leaky. Use only on the critical path.
- **High-Vt (HVT)** - slow but low-leakage. Use everywhere with slack.

Tools swap in HVT cells off the critical path to cut leakage with no speed loss -
the cheapest leakage win there is.

## Power domains and UPF

A chip is partitioned into **power domains** that can be at different voltages, or
switched off entirely (power gating with sleep transistors). Crossing a domain
boundary needs **level shifters** (voltage change) and **isolation cells** (so a
powered-down output does not float into a live block). The intent is captured in
**UPF** (Unified Power Format) - a side file telling the tools the supplies,
switches, level shifters, and isolation, kept separate from the RTL.

```mermaid
flowchart LR
  ALWAYS["always-on domain"] -->|isolation + level shift| GATED["switchable domain"]
  PMU["power manager"] -->|enable| SW["sleep transistor"]
  SW --> GATED
```

```systemverilog
// RTL stays power-agnostic; intent lives in UPF, but enables enable gating:
module core (input logic clk, en, rst_n, input logic [7:0] d,
             output logic [7:0] q);
  always_ff @(posedge clk or negedge rst_n)
    if (!rst_n) q <= '0;
    else if (en) q <= d;   // 'en' lets the tool clock-gate this register
endmodule
```

```python
def dvfs_power(f_rel: float, vmin: float = 0.7) -> float:
    v = vmin + (1 - vmin) * f_rel     # voltage tracks frequency
    return f_rel * v**2               # power ~ f * V^2
```

> **Practical insight:** the big wins stack - DVFS + clock gating + multi-Vt +
> power gating together cut a phone SoC's power by an order of magnitude versus a
> naive design. UPF lets you describe all of it without touching functional RTL.

**Next:** the clock that drives it all.

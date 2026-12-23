# Digital logic & a bit of history

The world is analog - voltages vary continuously - but **digital** circuits
agree to read only **two** levels: **0** (low) and **1** (high). That one
decision buys enormous **noise immunity**: a 0.3 V glitch can't turn a 0 into a
1 when "0" means "below 0.8 V" and "1" means "above 2.0 V". Everything in a CPU,
phone, or FPGA is built from this idea.

```plot
{"title": "A clock: the heartbeat that paces every digital circuit", "xLabel": "time", "yLabel": "logic level", "xRange": [0, 4], "yRange": [-0.3, 1.4], "grid": true, "controls": [{"name": "f", "range": [0.5, 3], "value": 1, "label": "clock frequency"}], "animate": {"param": "t", "range": [0, 4], "label": "scrub time"}, "functions": [{"expr": "mod(floor(2*f*x), 2)", "label": "clk"}], "points": [{"xExpr": "t", "yExpr": "mod(floor(2*f*t), 2)", "label": "now", "color": "#dc2626", "size": 7, "trail": true}]}
```

Press **Play** and watch the dot ride the clock; drag **frequency** to speed it
up. A real chip's clock does this billions of times a second.

## A short history

- **1847/1854 - George Boole** invents the algebra of **true/false** - logic as
  math, decades before any machine could use it.
- **1937 - Claude Shannon's master's thesis** shows that Boolean algebra
  describes **switching circuits** (relays). This is the founding insight of
  digital design - arguably the most influential thesis ever written.
- **1947 - the transistor** (Bardeen, Brattain, Shockley) gives a tiny, fast
  electronic switch. **TTL** then **CMOS** logic families follow.
- **1980s - HDLs.** As chips grew to millions of gates, engineers stopped
  drawing schematics and started *describing* hardware in text: **VHDL** (1983,
  US DoD) and **Verilog** (1984, later **SystemVerilog**, 2005).
- **Today - verification dominates.** Most chip effort is *checking* the design.
  Python-based **CocoTB** brought modern software testing to hardware.

> **What this track covers:** Boolean logic and combinational circuits, then
> sequential logic and FSMs, then datapaths and advanced design - always in both
> **SystemVerilog** and **VHDL**, and verified with **CocoTB**. We show the code
> and the waveforms; running it on a simulator is the one step you do outside
> the browser.

**Next:** the atoms of digital logic - gates and Boolean algebra.

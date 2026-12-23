# The power grid overview: generation, transmission & distribution

Electricity travels a long way from where it is made to where it is used. The
grid is organized in three stages, stitched together by transformers.

```mermaid
flowchart LR
  GEN["generation 10-25 kV"] --> SU["step-up xfmr"]
  SU --> TX["transmission 110-765 kV"]
  TX --> SUB["substation step-down"]
  SUB --> DIST["distribution 4-35 kV"]
  DIST --> SD["service xfmr"]
  SD --> LOAD["customer 120-400 V"]
```

## 1. Generation

Power plants (gas, hydro, nuclear, wind, solar) spin generators producing AC at
10-25 kV. Each plant is synchronized so its phase angle and 50/60 Hz frequency
match the rest of the grid exactly.

## 2. Transmission - go high to lose less

To send power across hundreds of kilometers, the voltage is stepped **way up** to
110-765 kV. Why? Line losses are $P_{loss} = I^2 R$. For a given power
$P = VI$, raising $V$ slashes the current $I$, and the loss falls with the
**square** of that current. Slide the transmission voltage and watch losses
collapse:

```plot
{"title": "Line loss vs transmission voltage (100 MW over a fixed line)", "xLabel": "transmission voltage (kV)", "yLabel": "I^2 R loss (relative)", "xRange": [100, 765], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "Pmw", "range": [50, 200], "value": 100, "label": "power delivered (MW)"}], "functions": [{"expr": "(Pmw/100)^2 * (138/x)^2", "label": "loss (relative to 138 kV, 100 MW)"}]}
```

This is the entire reason transmission runs at such terrifying voltages.

## 3. Distribution - bring it back down

Near towns, substations step voltage down to 4-35 kV for local **distribution
feeders**, then pole/pad transformers drop it to the 120-400 V at your outlets.

## The grid as a network

The high-voltage transmission system is a **meshed** network (many loops) so
power can reroute around an outage. Distribution is usually **radial** (tree-like)
- simpler, but a fault downstream darkens everything beyond it.

## Real-world example

A wind farm at 690 V steps up to 33 kV to collect turbines, then to 275 kV to
join the transmission grid, travels 200 km, and steps down through substations to
reach homes. The 2003 Northeast blackout showed the flip side of an
interconnected grid: a local fault cascaded across eight US states and Ontario in
minutes.

```matlab
P = 100e6; R = 5;                  % 100 MW, 5 ohm line
loss_138 = (P/138e3)^2 * R;        % loss at 138 kV
loss_765 = (P/765e3)^2 * R;        % loss at 765 kV (far smaller)
```

```python
P = 100e6; R = 5                   # 100 MW, 5 ohm line
loss_138 = (P/138e3)**2 * R        # loss at 138 kV
loss_765 = (P/765e3)**2 * R        # loss at 765 kV
```

**Next:** the device that makes all this voltage-changing possible.

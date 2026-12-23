# Termination schemes

**Termination** kills reflections by adding a resistor (or network) so the line
"sees" an impedance equal to Z₀ at one or both ends, driving Γ → 0. Choosing the
scheme trades off power, signal quality, and component count.

**Series (source) termination** — a resistor **at the driver**, sized so
`R_series + R_driver = Z₀`. The edge launches at half amplitude, travels to the
(unterminated) load where it **doubles** (Γ ≈ +1) to full amplitude, and the
reflection returns and is **absorbed** at the source. Cheap, **low power** (no DC
path), and excellent for **point-to-point** nets — but only correct at the
*single* far end (the line is at half-voltage during the round trip).

```
driver --[Rs]---------------- load (high-Z)
        Rs + Rdrv = Z0
```

**Parallel termination** — a resistor **at the load** to ground (or VCC), equal to
Z₀. The line is matched at the far end, so the edge is absorbed on first arrival —
great for **multi-drop** buses and best signal fidelity — but it draws **constant
DC current** (power) and loads the driver.

**Thévenin termination** — two resistors at the load (to VCC and GND) that parallel
to Z₀ while setting a bias level. Common on buses (e.g. older DDR), but burns power
in both resistors.

**AC termination** — a resistor **in series with a capacitor** to ground at the
load: looks like Z₀ to fast edges but blocks DC, **saving static power**. The cap
value is a tuning compromise.

**Differential termination** — a single resistor across the pair (≈100 Ω) for
differential signaling (next course).

Choosing:

```
Point-to-point, low power?   -> series (source) termination
Multi-drop bus, best SI?     -> parallel termination
Need DC bias level?          -> Thévenin
Save static power on a bus?  -> AC termination
```

The unifying idea: **present Z₀ where reflections would otherwise occur.**
Termination is the single most important reflection cure in high-speed design —
and where you place it (source vs load) follows directly from the topology.

# Precise Point Positioning (PPP)

RTK is superb but needs a nearby base station or network. **Precise Point
Positioning (PPP)** achieves high accuracy with a **single receiver
anywhere on Earth** - no local base - by replacing local corrections with
**precise global products**.

The key ingredients:

- **Precise satellite orbit and clock products** - instead of trusting the
  broadcast ephemeris, PPP uses precise orbits and clocks computed
  globally (for example by the **IGS**, the International GNSS Service).
  This removes the satellite clock and orbit errors.
- **Dual-frequency measurements** - to form the iono-free combination and
  cancel the ionosphere.
- **Careful modelling** of everything else - tropospheric delay (estimated
  as an unknown), solid-earth tides, antenna phase centres, relativity.
- **Carrier phase** for precision, so PPP also estimates float ambiguities.

Because PPP has no base to difference against, it must **estimate more
unknowns itself** (receiver clock, tropospheric delay, ambiguities), which
takes time to settle - the classic drawback is a **convergence period** of
tens of minutes to reach centimetre accuracy. Modern **PPP-AR**
(ambiguity resolution) and **PPP-RTK** hybrids using regional corrections
shorten this dramatically.

The processing model, in words: start from the iono-free pseudorange and
carrier, apply the precise clock and orbit, and estimate the rest in a
filter:

```python
# PPP observation model (conceptual, iono-free combination)
def ppp_residual(P_if, Phi_if, sat_pos_precise, sat_clk_precise,
                 rx_pos, rx_clk, tropo, amb_if):
    rho = geometric_range(sat_pos_precise, rx_pos)
    code_pred    = rho + rx_clk - sat_clk_precise + tropo
    carrier_pred = rho + rx_clk - sat_clk_precise + tropo + amb_if
    return (P_if - code_pred, Phi_if - carrier_pred)
# a Kalman filter estimates rx_pos, rx_clk, tropo and amb_if over time
```

```mermaid
graph TD
    IGS["Precise orbit and clock products"] --> PPP["PPP engine"]
    DUAL["Dual frequency iono free"] --> PPP
    MODEL["Tropo tides antenna models"] --> PPP
    RX["Single receiver anywhere"] --> PPP
    PPP --> CONV["Converges over tens of minutes"]
    CONV --> CM["Centimetre to decimetre position"]
```

Remember: RTK differences against a nearby base; PPP instead uses precise
global orbit and clock products and models everything, giving worldwide
high accuracy from one receiver - at the cost of a convergence time.

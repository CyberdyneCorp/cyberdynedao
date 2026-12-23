# Air quality monitoring and standards

You cannot manage what you do not measure. **Ambient air-quality
monitoring** compares measured concentrations against **health-based
standards** to protect the public and to trigger action.

Measurement methods span a range of cost and accuracy:

- **Reference (regulatory) monitors** - gravimetric filters for PM,
  chemiluminescence for NOx, UV fluorescence for SO2, non-dispersive
  infrared for CO. Accurate but expensive and sparse.
- **Low-cost sensors** - optical PM sensors and electrochemical gas
  sensors give dense, real-time coverage but need calibration.
- **Remote sensing** - satellite instruments (e.g. Sentinel-5P TROPOMI)
  map pollutants like NO2 over whole regions.

Standards set the limits. The **US EPA NAAQS**, **WHO air-quality
guidelines** (tightened in 2021), and Brazil's **CONAMA Resolution 491/2018**
specify concentration limits over averaging periods. For example, WHO 2021
sets PM2.5 at 5 ug/m3 annual and 15 ug/m3 for 24 hours.

To communicate risk, agencies collapse several pollutants into one **Air
Quality Index (AQI)** using linear interpolation between breakpoints:

```text
AQI (piecewise linear interpolation for a pollutant):

  AQI = ( (I_hi - I_lo) / (C_hi - C_lo) ) * (C - C_lo) + I_lo

  C            = measured concentration
  C_lo, C_hi   = concentration breakpoints bracketing C
  I_lo, I_hi   = index values at those breakpoints

The reported AQI is the maximum across all measured pollutants.
```

Data quality hinges on siting, calibration, and completeness. Reference
methods are defined by standards bodies (US EPA reference methods, ABNT
NBR procedures) so results are comparable across networks.

```mermaid
graph LR
    AMB["Ambient air"] --> MON["Monitors reference and low cost"]
    SAT["Satellite remote sensing"] --> DATA["Air quality data"]
    MON --> DATA
    DATA --> COMP["Compare to standards"]
    COMP --> AQI["Air quality index"]
    AQI --> ACTION["Public alert and control action"]
```

Remember: match the method to the need, calibrate relentlessly, and judge
the numbers against a defined standard. The AQI turns raw concentrations
into a message the public can act on.

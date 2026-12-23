# Particulate control - cyclones, baghouses, precipitators

To remove particles from a gas stream, engineers pick a device based on
the **particle size**, the **loading**, the **temperature**, and the
required **efficiency**. Three families dominate.

**Cyclones** spin the gas so inertia flings particles to the wall. They
are cheap and rugged but only good for coarse particles (roughly above
5-10 micrometres). Their key spec is the **cut diameter** - the size
collected at 50 percent efficiency:

```text
Cyclone cut diameter (Lapple):
  d_pc = sqrt( 9 * mu * W / (2 * pi * N_e * v_i * (rho_p - rho_g)) )

  mu    = gas viscosity (kg/m-s)
  W     = inlet width (m)
  N_e   = effective number of turns (typically about 5)
  v_i   = inlet gas velocity (m/s)
  rho_p, rho_g = particle and gas density (kg/m^3)

Smaller d_pc means finer particles are captured.
```

**Baghouses (fabric filters)** pass the gas through cloth bags; a **dust
cake** builds up and does most of the filtering, reaching over 99 percent
even on fine particles. The design metric is the **air-to-cloth ratio**
(filtration velocity):

```text
  Air-to-cloth ratio = Q / A_cloth   (m/min or m3/min per m2)
  Lower ratio -> lower pressure drop and longer bag life.
```

**Electrostatic precipitators (ESPs)** charge particles in a corona field
and collect them on grounded plates. Efficiency follows the
**Deutsch-Anderson equation**:

```text
  eta = 1 - exp( - w * A / Q )

  w = drift (migration) velocity of charged particles (m/s)
  A = total collecting plate area (m^2)
  Q = gas volumetric flow rate (m^3/s)

Doubling A does not double the penetration - efficiency approaches 100
percent only asymptotically.
```

```mermaid
graph LR
    GAS["Dusty gas stream"] --> CYC["Cyclone coarse particles"]
    CYC --> ESP["Precipitator or baghouse fine particles"]
    ESP --> CLEAN["Cleaned gas to stack"]
    ESP --> HOP["Collected dust to hopper"]
```

Remember: match the device to the particle size. Cyclones knock out the
coarse load cheaply; baghouses and ESPs polish the fine fraction to high
efficiency - often staged in series.

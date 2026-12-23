# The climate system and the greenhouse effect

Earth's temperature is set by a simple balance: energy arriving from the
Sun must, on average, equal energy radiated back to space. The **incoming
solar flux** at the top of the atmosphere averages about 1361 W/m2 (the
**solar constant**), spread over the planet's disk and reflected in part
by clouds, ice and aerosols - the **albedo**.

Start with the **effective temperature** the Earth would have with *no*
atmosphere, from the Stefan-Boltzmann law balancing absorbed sunlight
against emitted infrared:

```text
Absorbed solar = Emitted infrared
(S/4)(1 - a)   = sigma * Te^4

  S     = 1361 W/m2   (solar constant)
  a     = 0.30        (planetary albedo, dimensionless)
  sigma = 5.67e-8 W/m2/K4  (Stefan-Boltzmann constant)

Te = [ S (1 - a) / (4 sigma) ]^(1/4)
   = [ 1361 * 0.70 / (4 * 5.67e-8) ]^(1/4)
   = 255 K  =  about -18 C
```

That -18 C is far colder than the observed **+15 C** surface average. The
**33 C gap** is the **natural greenhouse effect**: gases such as water
vapour, carbon dioxide and methane are transparent to incoming sunlight
but **absorb and re-emit outgoing infrared**, warming the surface below.

Adding more greenhouse gas thickens this blanket - the **enhanced
greenhouse effect** that drives modern warming. The climate is a coupled
system of atmosphere, ocean, ice (cryosphere), land and biosphere, all
exchanging energy and carbon:

```mermaid
graph TD
    SUN["Incoming solar shortwave"] --> ATM["Atmosphere"]
    ATM --> SURF["Surface absorbs energy"]
    SURF --> IR["Outgoing infrared longwave"]
    IR --> GHG["Greenhouse gases absorb infrared"]
    GHG --> BACK["Re-emitted back to surface"]
    BACK --> WARM["Surface warms above 255 K"]
```

Remember: the greenhouse effect is not a pollutant leak but a physical
energy balance - the natural version keeps Earth habitable, and adding
gas shifts the balance toward warming.

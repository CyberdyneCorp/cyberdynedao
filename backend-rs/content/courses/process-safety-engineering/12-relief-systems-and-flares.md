# Relief systems and flares

No matter how good the controls, equipment can still be **over-pressured** -
by a blocked outlet, external fire, thermal expansion, a control failure,
or a runaway reaction. The last line of defence for the equipment itself
is the **pressure relief system**, designed to **API 520/521** and built
to the **ASME Boiler and Pressure Vessel Code (BPVC) Section VIII**.

A **pressure relief valve (PRV/PSV)** is a self-actuated device that opens
when pressure reaches the **set pressure** and recloses when it falls,
venting excess material to a safe location. Two broad types:

- **Conventional / balanced-bellows spring PRV** - opens proportionally;
  the workhorse for most services.
- **Rupture disc** - a one-shot bursting membrane, used for fast pressure
  rise, very corrosive service, or upstream of a PRV to protect it.

Relief sizing is a two-step process: determine the **worst-case relieving
scenario** (the governing case sets the required rate) then size the
orifice for it. The classic fire-case heat input uses the **API 521**
formula:

```text
API 521 fire case (adequate drainage, prompt firefighting):
    Q = 21000 * F * A^0.82        [Q in BTU/hr, A = wetted area, ft2]
    F = environment factor (1.0 bare vessel)

Required vapor relief rate:   W = Q / h_fg    [mass/time]
    h_fg = latent heat of vaporization of the relieving fluid

Then size the orifice area with the API 520 vapor equation and pick the
next-larger standard orifice (D, E, F ... T letter designations).
```

A worked required-rate example:

```text
Fire-exposed vessel:  wetted area A = 300 ft2,  F = 1.0
Q = 21000 * 1.0 * 300^0.82
  = 21000 * 111.5  =  2.34e6 BTU/hr

Relieving fluid latent heat  h_fg = 150 BTU/lb
Required relief rate W = 2.34e6 / 150 = 15,600 lb/hr of vapor
-> size the PSV orifice for >= 15,600 lb/hr, round up to standard orifice.
```

The PRV has to discharge somewhere. Hydrocarbons and toxics are routed
through a **relief header** to a **flare**, which burns the released gas so
it leaves as mostly CO2 and water instead of a flammable or toxic cloud. A
flare needs a **knockout drum** (removes liquid so you do not rain burning
droplets), a reliable **pilot and ignition**, **purge gas** to keep air
out of the header (preventing an explosive mixture), and often a **steam or
air assist** for smokeless combustion.

```mermaid
graph LR
    OP["Overpressure scenario"] --> PSV["Relief valve lifts at set pressure"]
    PSV --> HDR["Relief header"]
    HDR --> KO["Knockout drum removes liquid"]
    KO --> FLR["Flare stack"]
    FLR --> BURN["Burns gas to CO2 and water"]
    PURGE["Purge gas keeps air out"] --> HDR
```

Remember: relief valves protect the equipment by venting overpressure for
the worst credible scenario (often fire), sized to API 520/521 and ASME
VIII; the flare then safely destroys what is vented, with a knockout drum,
purge and reliable ignition making that disposal safe.

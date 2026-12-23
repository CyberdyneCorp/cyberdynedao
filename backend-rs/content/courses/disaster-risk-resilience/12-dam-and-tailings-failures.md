# Dam and tailings failures

Dams store enormous potential energy. When one fails, that energy
releases almost instantly as a **flood wave**. **Tailings dams** - which
hold mining waste as a slurry - are especially dangerous: the released
material is a dense, fast mud that behaves like a debris flow. Brazil
learned this at catastrophic cost in **Mariana (Fundao, 2015)** and
**Brumadinho (2019)**, where a tailings-dam collapse killed 270 people in
minutes.

Failure modes include **overtopping** (flood exceeds spillway),
**internal erosion / piping** (seepage washes out fines), and, for
tailings, **static liquefaction** (loose saturated tailings suddenly lose
strength and flow). A first estimate of the outflow uses a peak-breach
relation:

```text
Peak breach discharge (regression on dam-break case history)
  Qp = 0.0039 x V ^ 0.8122     (Qp in m3/s, V = reservoir volume in m3)
                                (Froehlich-type empirical form)

  Example: V = 12,000,000 m3
  Qp = 0.0039 x 12,000,000 ^ 0.8122
     = 0.0039 x 5.0e5 (approx) = about 1,960 m3/s peak outflow

Arrival time of the wave (very rough):
  t = distance / wave celerity,  celerity c ~ sqrt(g x depth)
  10 km downstream, wave depth ~4 m:  c ~ sqrt(9.81 x 4) ~ 6.3 m/s
  t ~ 10,000 / 6.3 ~ 1,600 s ~ 27 minutes
```

Those numbers explain why **downstream warning time is measured in
minutes**, and why siting people below a tailings dam is so hazardous.

Management is now heavily regulated. Brazil's **ANM** and law after
Brumadinho ban the riskiest **upstream** construction method, require a
**dam-break study**, a mapped **self-rescue zone (ZAS)**, sirens, and an
emergency action plan (**PAEBM**). Engineering controls include proper
drainage, monitored pore pressure, and buttressing.

```mermaid
graph TD
    TRIGGER["Overtopping or liquefaction"] --> BREACH["Dam breach"]
    BREACH --> WAVE["Flood or mud wave"]
    WAVE --> ZAS["Self rescue zone downstream"]
    STUDY["Dam break study"] --> MAP["Inundation map"]
    MAP --> SIREN["Sirens and evacuation plan"]
    ZAS --> SIREN
```

Remember: for a dam, the study, the inundation map, and the siren chain
exist because the wave can arrive in **minutes** - preparedness downstream
matters as much as the structure itself.

# Natural and technological hazards

A **hazard** is a process or event that can cause harm. Hazards split
into two broad families:

- **Natural hazards** - hydrometeorological (floods, droughts, storms),
  geophysical (landslides, earthquakes), and climatological (wildfires,
  heatwaves).
- **Technological (na-tech) hazards** - failures of human systems:
  chemical spills, industrial explosions, dam and tailings breaches.
  These often *cascade* from a natural trigger - a flood that ruptures a
  pipeline is a **na-tech** event.

Risk is the combination of three factors. A widely used relation:

```text
Risk = Hazard x Exposure x Vulnerability

Hazard        - probability and intensity of the damaging event
Exposure      - people and assets located where the hazard acts
Vulnerability - the degree to which they are harmed when it hits
                (mitigated by Capacity - preparedness and resources)

Worked example (annual expected loss):
  Hazard        P(flood in a year) = 0.02   (a 1-in-50-year flood)
  Exposure      value at risk      = R$ 20,000,000
  Vulnerability damage fraction    = 0.30
  Expected Annual Loss = 0.02 x 20,000,000 x 0.30 = R$ 120,000
```

Managing risk is a continuous **disaster risk management (DRM) cycle**,
not a one-off. The UN **Sendai Framework (2015-2030)** organises it
around four priorities: understand risk, strengthen governance, invest in
resilience, and enhance preparedness for "build back better".

```mermaid
graph LR
    PREV["Prevention and mitigation"] --> PREP["Preparedness"]
    PREP --> RESP["Response"]
    RESP --> REC["Recovery and reconstruction"]
    REC --> PREV
```

Remember: you cannot manage what you have not measured. Estimating hazard,
exposure and vulnerability separately is the first step, because each one
is reduced by different actions.

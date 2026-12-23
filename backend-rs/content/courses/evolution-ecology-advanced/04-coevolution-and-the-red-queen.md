
# Coevolution and the Red Queen

**Coevolution** is reciprocal evolutionary change between interacting species:
each is a selective pressure on the other. It generates exquisite matches
(flowers and pollinators, plants and herbivore detoxification) and relentless
arms races (host immunity vs parasite evasion).

```mermaid
flowchart LR
  HOST["Host: resistance evolves"] --> PAR["Parasite: counter-adapts"]
  PAR --> HOST2["Host: new resistance"]
  HOST2 --> PAR2["Parasite: new evasion"]
  PAR2 --> RQ["Red Queen: running to stay in place"]
```

The **Red Queen hypothesis** (Van Valen) holds that species must constantly
evolve just to maintain relative fitness against coevolving antagonists — a major
explanation for the maintenance of **sexual reproduction**, which generates the
genotypic novelty needed to escape adapting parasites. Coevolution often shows
**negative frequency-dependent selection**: a host genotype is favoured only
while rare, because common genotypes are tracked by parasites. Fitness therefore
declines as a genotype becomes common, the hallmark signature.

```plot
{"title": "Negative frequency-dependent selection on a host genotype", "xLabel": "frequency of host genotype", "yLabel": "relative fitness", "xRange": [0, 1], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1-x", "label": "fitness falls as genotype spreads", "color": "#dc2626"}]}
```

**Next:** evolution at the bedside.

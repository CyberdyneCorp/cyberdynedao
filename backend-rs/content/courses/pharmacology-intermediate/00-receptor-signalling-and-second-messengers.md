
# Receptor signalling and second messengers

Receptor activation must be converted into a cellular response — and often
**amplified**. **GPCRs** are the largest druggable family. An agonist switches
the receptor to a GEF that loads GTP onto a heterotrimeric **G protein**;
$G\alpha$ and $G\beta\gamma$ then act on effectors. $G_s$ stimulates and $G_i$
inhibits **adenylyl cyclase** (changing cAMP, which activates **PKA**); $G_q$
activates **phospholipase C**, generating $IP_3$ (releasing $Ca^{2+}$) and DAG
(activating PKC).

The key feature is a **cascade**: one receptor activates many G proteins, each
enzyme makes many messenger molecules, so a few occupied receptors drive a large
response. This biochemical gain explains **spare receptors**. Signalling is
terminated by GTP hydrolysis, phosphodiesterases (degrading cAMP) and receptor
desensitisation via **GRK/β-arrestin**.

```mermaid
flowchart LR
  L[Agonist] --> GPCR
  GPCR --> G[G protein GTP exchange]
  G --> AC[Adenylyl cyclase]
  AC --> cAMP
  cAMP --> PKA[PKA: phosphorylates targets]
  PKA --> Resp[Cellular response]
```

**Next:** receptor theory and spare receptors.

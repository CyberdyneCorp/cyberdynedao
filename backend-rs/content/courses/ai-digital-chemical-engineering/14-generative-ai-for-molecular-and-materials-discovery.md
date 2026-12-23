# Generative AI for molecular and materials discovery

Prediction scores molecules that already exist. **Generative AI** does
something bolder: it **invents new ones**. Instead of searching a
catalogue, a generative model proposes novel structures optimized toward a
goal - high potency, low toxicity, a target band gap, an easier synthesis.
This is **inverse design**: specify the properties you want, and let the
model design molecules to match.

The main model families:

- **Variational autoencoders (VAEs)** - learn a continuous **latent
  space** of molecules; you optimize a property by moving through that
  space and decoding back to a structure.
- **Generative adversarial networks (GANs)** - a generator invents
  molecules while a discriminator judges realism.
- **Autoregressive and transformer models** - generate SMILES or graphs
  token by token, like a language model for chemistry.
- **Diffusion models** - increasingly used to generate 3D structures by
  denoising, including molecules directly in a protein pocket.

Generation is steered by **optimization**: reinforcement learning or
Bayesian optimization pushes the generator toward a **multi-objective**
target (potency AND solubility AND synthesizability), and a **scoring
function** (often the QSAR/property models from the previous lesson)
grades every proposal.

```python
# a design-make-test loop for generative molecular discovery
def optimize(generator, score_fn, steps=1000):
    best = []
    for _ in range(steps):
        candidates = generator.sample(batch=128)       # invent molecules
        scored = [(m, score_fn(m)) for m in candidates] # multi-objective score
        elite = top_k(scored, k=16)                     # keep the best
        generator.reinforce(elite)                      # bias toward them
        best = merge_best(best, elite)
    return dedupe_valid(best)                           # novel, valid, high-scoring
```

The same idea extends beyond drugs to **materials discovery** - proposing
polymers, catalysts, battery electrolytes and metal-organic frameworks
with target properties, a core method in the **Materials Genome** effort.

Two guardrails separate hype from value. **Validity and novelty**: a good
generator produces chemically valid, genuinely new structures, not
duplicates or nonsense. **Synthesizability**: a molecule you cannot make
is useless, so scores include a synthetic-accessibility term, and the loop
closes with real lab synthesis and testing - the **design-make-test**
cycle, now accelerated by self-driving labs.

```mermaid
graph LR
    GOAL["Target properties"] --> GEN["Generative model"]
    GEN --> CAND["Candidate molecules"]
    CAND --> SCORE["Multi objective scoring"]
    SCORE --> OPT["Optimize and reinforce"]
    OPT --> GEN
    SCORE --> LAB["Design make test in lab"]
    LAB --> GOAL
```

Remember: generative AI turns discovery from search into design - you
state the properties you want and the model invents candidates, but only
valid, novel and makeable molecules count.

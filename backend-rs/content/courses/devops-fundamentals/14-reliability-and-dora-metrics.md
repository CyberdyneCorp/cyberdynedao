# Reliability and DORA metrics

How do you know your DevOps is actually working? The **DORA** metrics
(from the DevOps Research and Assessment program) are the industry
standard, and research shows the best teams are better at **both** speed
and stability - the old idea that you trade one for the other is false.

The **four key metrics**:

- **Deployment Frequency** - how often you release to production. Elite
  teams deploy on demand, many times a day. (Speed)
- **Lead Time for Changes** - how long from a commit to it running in
  production. Shorter is better. (Speed)
- **Change Failure Rate** - what fraction of deployments cause a problem
  needing remediation. Lower is better. (Stability)
- **Time to Restore Service** - how quickly you recover when something
  does break. Shorter is better. (Stability)

Speed metrics improve with CI/CD and small batches; stability metrics
improve with testing, good release strategies, and fast rollback - the
practices from the earlier lessons.

Reliability is also a **culture**, drawn largely from **Site Reliability
Engineering (SRE)**:

- **Error budgets** - 100% reliability is the wrong target; you set an
  objective (say 99.9%) and the allowed unreliability is a *budget* you
  can spend on shipping features. Fast enough and reliable enough, not
  perfect.
- **Blameless postmortems** - after an incident, analyze the *system and
  process* that let it happen, not the individual. People are honest only
  when they are not punished, and honesty is how you actually fix causes.
- **Automate toil** - repetitive manual operational work is "toil";
  automating it is how Ops scales without just adding people.

```mermaid
graph TD
    SPEED["Speed"] --> DF["Deployment frequency"]
    SPEED --> LT["Lead time for changes"]
    STAB["Stability"] --> CFR["Change failure rate"]
    STAB --> TTR["Time to restore service"]
    STAB --> EB["Error budgets"]
    STAB --> PM["Blameless postmortems"]
```

Remember: measure both speed and stability, spend an error budget rather
than chase perfection, and learn from failure without blame.

# Putting it together - commit to production

Every piece connects into one path: a change flows from a developer's
commit all the way to running, observed software - automatically, safely,
and with feedback that improves the next change.

Follow one change end to end:

1. **Commit** - a developer pushes a small change to version control.
2. **CI** - the pipeline builds the code and runs the tests; a red build
   blocks the change immediately.
3. **Artifact** - a passing build produces a versioned artifact (often a
   container image pushed to a registry) - built once.
4. **Delivery** - the same artifact is promoted to staging and verified.
5. **Deployment** - it is released to production with a safe strategy
   (canary or blue-green), on a fleet an orchestrator keeps healthy.
6. **Observe** - logs, metrics and traces show how it behaves for real
   users; alerts fire on symptoms; DORA metrics track speed and stability.
7. **Feedback** - what you learn in production feeds the next plan -
   closing the loop.

Underneath it all, **infrastructure as code** defines the environments
this runs on, so every stage is reproducible and reviewed.

```mermaid
graph LR
    COMMIT["Commit"] --> CI["CI build and test"]
    CI --> ART["Versioned artifact"]
    ART --> STG["Deliver to staging"]
    STG --> PROD["Safe deploy to production"]
    PROD --> OBS["Observe logs metrics traces"]
    OBS --> FEEDBACK["Feedback to next change"]
    FEEDBACK --> COMMIT
```

None of this requires mastering every tool at once. Start with CI on one
project, add automated deployment, put your infrastructure in code, and
add observability. Each step shortens the loop between an idea and
knowing whether it worked - which is the whole purpose of DevOps. The
tool courses in this track (Docker, Kubernetes, Terraform, Ansible) are
where you go deep on each piece from here.

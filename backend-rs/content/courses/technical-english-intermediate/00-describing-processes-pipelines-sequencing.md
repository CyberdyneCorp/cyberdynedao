# Describing processes & pipelines (sequencing)

A pipeline is a sequence of steps. To explain one clearly, you need **sequencing
words** that put the steps in order.

| Stage | Sequencing words |
|---|---|
| start | [[keep]]"First,"[[/keep]] / [[keep]]"To begin,"[[/keep]] |
| middle | [[keep]]"Then,"[[/keep]] / [[keep]]"Next,"[[/keep]] / [[keep]]"After that,"[[/keep]] |
| end | [[keep]]"Finally,"[[/keep]] / [[keep]]"In the end,"[[/keep]] |

Put them together to describe a CI/CD pipeline:

> [[keep]]"First, the CI server checks out the code. Then it installs the
> dependencies. Next, it runs the tests. After that, it builds the image.
> Finally, it deploys to staging."[[/keep]]

Two more useful patterns. To say one step depends on another, use
[[keep]]"before"[[/keep]] and [[keep]]"after"[[/keep]]:

- [[keep]]"The tests run before the deployment."[[/keep]]
- [[keep]]"After the build passes, we deploy."[[/keep]]

To describe steps that happen automatically, the **passive voice** is common in
technical writing — *be* + past participle. We use it when *who* does the action
does not matter, only *what happens*:

- [[keep]]"The code is checked out."[[/keep]] (not "someone checks it out")
- [[keep]]"The image is built and pushed to the registry."[[/keep]]
- [[keep]]"Once the tests pass, the artifact is deployed."[[/keep]]

```mermaid
flowchart LR
    A["Checkout code"] --> B["Install deps"]
    B --> C["Run tests"]
    C --> D["Build image"]
    D --> E["Deploy to staging"]
```

When you present a diagram like this, narrate it with your sequencing words:
[[keep]]"First we check out the code, then we install the dependencies..."[[/keep]]
The diagram and your words together make the process easy to follow.

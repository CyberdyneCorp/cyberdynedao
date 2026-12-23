# Containers vs. virtual machines

Docker packages an app **and its dependencies** into a **container** — a
lightweight, isolated process that runs the same on any machine. "Works on my
machine" disappears.

```mermaid
flowchart TB
  subgraph VM[Virtual machines]
    H1[Hardware] --> HV[Hypervisor] --> G1[Guest OS + App] & G2[Guest OS + App]
  end
  subgraph C[Containers]
    H2[Hardware] --> OS[Host OS] --> D[Docker Engine] --> A1[App] & A2[App]
  end
```

- A **VM** virtualises hardware and ships a whole guest OS — heavy (GBs, slow
  to boot).
- A **container** shares the host kernel and isolates just the process — light
  (MBs, starts in milliseconds).

Three core ideas:

- **Image** — a read-only template (your app + dependencies).
- **Container** — a running instance of an image.
- **Registry** — where images are stored and shared (e.g. Docker Hub).

**Next:** running images and managing containers.

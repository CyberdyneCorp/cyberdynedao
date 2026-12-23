# Detection, response & defensive operations

Prevention fails eventually — mature security assumes breach and invests in
**detecting and responding** fast.

- **Logging & SIEM** — centralise logs (auth, network, app) into a **Security
  Information and Event Management** system that correlates events and alerts on
  suspicious patterns. You can't investigate what you didn't record.
- **Detection** — IDS/IPS, EDR on endpoints, anomaly detection. Tune to cut
  alert fatigue.
- **Incident response** — a rehearsed plan: **Prepare → Identify → Contain →
  Eradicate → Recover → Learn.** The post-incident review (blameless) is where
  you actually get safer.
- **Zero trust** — drop the idea of a trusted internal network. **Never trust,
  always verify**: authenticate and authorize every request, every device, every
  time; micro-segment so a foothold can't spread.
- **Cloud & container security** — lock down IAM (least privilege), scan images,
  don't run as root, keep secrets out of images, isolate workloads, watch for
  misconfigured storage (a top cause of leaks).

The defender's edge is **practice**: tabletop exercises, red-team/blue-team
drills, and treating every near-miss as a lesson. Security is a continuous loop,
not a finish line.

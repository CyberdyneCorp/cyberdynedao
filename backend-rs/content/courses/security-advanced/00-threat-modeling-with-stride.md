# Threat modeling with STRIDE

Threat modeling is structured paranoia done **at design time**, when fixes are
cheap. **STRIDE** is a checklist of six threat categories — walk each component
and trust boundary and ask "how could this be attacked?":

- **S**poofing — pretending to be someone/something else → *authentication*.
- **T**ampering — altering data or code → *integrity (hashes, signatures)*.
- **R**epudiation — denying an action → *audit logs, signatures*.
- **I**nformation disclosure — leaking data → *encryption, access control*.
- **D**enial of service — exhausting resources → *rate limits, quotas*.
- **E**levation of privilege — gaining unauthorised rights → *least privilege,
  isolation*.

The process: draw a **data-flow diagram**, mark **trust boundaries**, enumerate
threats per element with STRIDE, then decide to **mitigate, eliminate,
transfer, or accept** each. Prioritise by likelihood × impact.

Done early, a one-hour threat model catches design flaws that no amount of later
testing would find — because you can't test your way out of a fundamentally
insecure design.

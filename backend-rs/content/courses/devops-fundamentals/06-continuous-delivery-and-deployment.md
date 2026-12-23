# Continuous Delivery and Deployment

Once CI produces a tested build (an **artifact**), the next question is
getting it to users. Two related terms:

- **Continuous Delivery** - every change that passes CI is *automatically
  prepared* for release and could be deployed at the push of a button. A
  human makes the final go/no-go call.
- **Continuous Deployment** - one step further: every change that passes
  the pipeline is *automatically deployed to production*, no human gate.

Both extend the pipeline past testing into **environments** - typically a
promotion path where a build proves itself before reaching users:

```yaml
# extending the pipeline: build -> deploy to staging -> deploy to prod
deploy-staging:
  needs: build-and-test          # only if CI passed
  run: ./deploy.sh staging
deploy-production:
  needs: deploy-staging          # promote the SAME artifact
  environment: production        # may require an approval
  run: ./deploy.sh production
```

The rule: **build the artifact once, promote the same artifact** through
staging to production. Rebuilding per environment risks shipping
something you never tested.

Because deploying often still carries risk, safe **release strategies**
limit the blast radius:

- **Blue-green** - run two identical environments; deploy to the idle one
  ("green"), then switch traffic over. Instant rollback: switch back.
- **Canary** - route a small percentage of traffic to the new version;
  watch the metrics; ramp up only if it stays healthy.
- **Rolling** - replace instances a few at a time so the service stays up.
- **Feature flags** - deploy code dark, then turn a feature on for a
  subset of users independently of the deploy.

```mermaid
graph LR
    ART["Tested artifact"] --> STG["Deploy to staging"]
    STG --> CHK["Automated checks and approval"]
    CHK --> CAN["Canary small traffic slice"]
    CAN --> HEALTHY["Metrics healthy"]
    HEALTHY --> FULL["Roll out to all users"]
    CAN --> ROLL["Unhealthy roll back"]
```

Remember: delivery makes every good build *releasable*; deployment makes
it *released*; release strategies make releasing *safe*.

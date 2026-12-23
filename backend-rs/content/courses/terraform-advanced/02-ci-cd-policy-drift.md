# CI/CD, policy & drift

## Automated pipelines

Run Terraform in CI so changes are reviewed like code:

```bash
terraform init -input=false
terraform plan -out=tfplan        # plan as an artifact
terraform apply -input=false tfplan   # apply the exact reviewed plan
```

Gate `apply` behind a merge/approval; save the plan so apply does exactly what
was reviewed.

## Policy as code

Enforce rules before apply with **Sentinel** or **OPA/conftest** — e.g. "no
public S3 buckets", "only approved instance types". Tools like Terraform Cloud,
Atlantis, and Spacelift wrap this workflow.

## Drift detection

If someone changes infra by hand, real state **drifts** from config. Detect it:

```bash
terraform plan -detailed-exitcode   # exit 2 = drift exists
```

Run this on a schedule to catch out-of-band changes and re-converge.

**Next:** production practices.

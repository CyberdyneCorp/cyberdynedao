# Production practices

## Compose, don't repeat

Build a library of small modules (network, db, service) and assemble them per
environment. Pin module and provider **versions** for reproducible builds:

```hcl
module "vpc" {
  source  = "terraform-aws-modules/vpc/aws"
  version = "5.8.1"
}
```

## Secrets

Never hard-code secrets or commit `*.tfvars` with them. Pull from a secrets
manager at plan/apply time and mark outputs `sensitive = true`:

```hcl
output "db_password" {
  value     = aws_db_instance.main.password
  sensitive = true        # hidden from CLI output
}
```

## Importing & testing

- `terraform import` brings existing resources under management.
- Validate modules with `terraform validate`, `tflint`, and integration tests
  (**Terratest**) in CI.
- Separate state per environment and per blast-radius so a bad apply can't take
  everything down.

**Next:** test what you've learned.

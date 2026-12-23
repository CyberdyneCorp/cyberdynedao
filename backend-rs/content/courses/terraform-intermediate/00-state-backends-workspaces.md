# State, backends & workspaces

A local `terraform.tfstate` doesn't work for teams — two people applying at once
corrupts it. A **remote backend** stores state centrally and **locks** it so
only one apply runs at a time.

```hcl
terraform {
  backend "s3" {
    bucket         = "my-tf-state"
    key            = "prod/app.tfstate"
    region         = "us-east-1"
    dynamodb_table = "tf-locks"   # state locking
  }
}
```

- State is the source of truth Terraform diffs against — protect it (versioning,
  encryption).
- **Workspaces** let one config manage multiple instances (e.g. dev/staging)
  with separate state:

```bash
terraform workspace new staging
terraform workspace select prod
```

For real environment separation, many teams prefer separate state files/dirs
over workspaces.

**Next:** packaging config into modules.

# The Terraform workflow

Four commands cover day-to-day use:

```bash
terraform init      # download providers, set up the working dir
terraform plan      # preview: what will be created/changed/destroyed
terraform apply     # make it real (asks for confirmation)
terraform destroy   # tear it all down
```

## Plan before apply

`plan` shows a diff — `+` create, `~` update, `-` destroy — *before* anything
changes. Reviewing the plan is the safety habit that prevents accidents.

## State

Terraform records what it manages in a **state file** (`terraform.tfstate`).
On the next `apply` it compares desired config against state to compute the
minimal change. **Never edit state by hand**, and for teams keep it in a shared
**remote backend** (next course) rather than on your laptop.

```bash
terraform fmt        # format files
terraform validate   # check syntax
```

**Next:** test what you've learned.

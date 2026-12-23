# Infrastructure as Code

**Infrastructure as Code (IaC)** means defining your servers, networks,
databases and other resources in **version-controlled files** instead of
clicking through a console. The files are the source of truth; a tool
makes the real infrastructure match them.

Why it matters:

- **Reproducible** - stand up an identical environment from the same code,
  every time. No "works on the one server someone configured by hand."
- **Versioned and reviewed** - infrastructure changes go through the same
  pull-request review and history as application code.
- **Auditable and recoverable** - the files document exactly what exists;
  rebuild after a disaster by re-applying them.

A **declarative** example in Terraform - you describe the *desired state*,
the tool figures out the steps:

```hcl
# main.tf - desired state: one web server on AWS
resource "aws_instance" "web" {
  ami           = "ami-0abcd1234"
  instance_type = "t3.micro"
  tags = { Name = "web-server" }
}
```

Run `terraform plan` and it shows the diff between the world and your
files; `terraform apply` makes reality match. Two ideas make this safe:

- **Declarative over imperative** - you state *what* you want, not the
  step-by-step *how*. The tool computes the changes needed.
- **Idempotent** - applying the same config repeatedly converges to the
  same state. Already-correct resources are left alone; only drift is
  fixed. (Ansible, Terraform, and friends are built around this.)

IaC covers two overlapping jobs: **provisioning** (creating the servers
and networks - Terraform, CloudFormation) and **configuration
management** (setting up what runs on them - Ansible, Chef, Puppet).

```mermaid
graph LR
    CODE["Infra defined in files"] --> VCS["Version control and review"]
    VCS --> PLAN["Plan shows the diff"]
    PLAN --> APPLY["Apply makes reality match"]
    APPLY --> STATE["Desired state reached"]
    STATE --> IDEM["Idempotent re-apply is safe"]
```

Remember: if you configured it by hand, you cannot reliably reproduce it.
Put the infrastructure in code and let the diff drive the change.

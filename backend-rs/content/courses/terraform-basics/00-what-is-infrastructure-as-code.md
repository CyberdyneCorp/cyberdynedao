# What is Infrastructure as Code?

Instead of clicking around a cloud console, **Infrastructure as Code (IaC)**
describes your servers, networks and databases in text files you version in
git. **Terraform** is the most popular IaC tool — declarative and cloud-
agnostic.

You declare the **desired state**; Terraform figures out the API calls to make
reality match.

```hcl
terraform {
  required_providers {
    aws = { source = "hashicorp/aws", version = "~> 5.0" }
  }
}

provider "aws" {
  region = "us-east-1"
}

resource "aws_instance" "app" {
  ami           = "ami-0abc123"
  instance_type = "t3.micro"
  tags = { Name = "app-server" }
}
```

- A **provider** (aws, gcp, azure, kubernetes…) knows how to talk to a platform.
- A **resource** is one piece of infrastructure.
- Terraform tracks what it created in **state** (next lessons).

**Next:** resources, variables, and outputs.

# Modules

A **module** is a reusable bundle of resources with inputs and outputs — the
unit of DRY in Terraform. Any directory of `.tf` files is a module; you call it
from another.

```hcl
# modules/web/variables.tf
variable "name" { type = string }

# modules/web/main.tf
resource "aws_instance" "this" {
  ami           = "ami-0abc123"
  instance_type = "t3.micro"
  tags = { Name = var.name }
}

# modules/web/outputs.tf
output "id" { value = aws_instance.this.id }
```

Call it:

```hcl
module "web" {
  source = "./modules/web"
  name   = "frontend"
}

# use its output:
# module.web.id
```

`source` can also point at the **Terraform Registry** or a git repo
(`source = "terraform-aws-modules/vpc/aws"`). Compose small modules into
environments.

**Next:** dynamic expressions and data sources.

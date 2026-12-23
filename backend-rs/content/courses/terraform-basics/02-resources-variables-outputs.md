# Resources, variables & outputs

Terraform's language is **HCL** (HashiCorp Configuration Language).

## Variables — parameterise your config

```hcl
variable "instance_type" {
  type    = string
  default = "t3.micro"
}

resource "aws_instance" "app" {
  ami           = "ami-0abc123"
  instance_type = var.instance_type     # reference with var.
}
```

Set them via `-var`, a `terraform.tfvars` file, or environment
(`TF_VAR_instance_type`).

## Outputs — surface useful values

```hcl
output "public_ip" {
  value = aws_instance.app.public_ip
}
```

## References build a dependency graph

Referencing one resource from another (`aws_instance.app.id`) tells Terraform
the order to create things — it builds a graph and parallelises the rest. All
`.tf` files in a directory are loaded together.

**Next:** the everyday workflow.

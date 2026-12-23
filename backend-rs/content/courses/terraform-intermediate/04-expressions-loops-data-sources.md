# Expressions, loops & data sources

## locals and expressions

```hcl
locals {
  common_tags = { project = "cyberdyne", env = terraform.workspace }
}
```

## count and for_each — create many

```hcl
resource "aws_instance" "node" {
  count         = 3                      # node[0], node[1], node[2]
  ami           = "ami-0abc123"
  instance_type = "t3.micro"
}

resource "aws_iam_user" "u" {
  for_each = toset(["ada", "bob"])       # keyed by name
  name     = each.key
}
```

`for_each` is usually safer than `count` — adding/removing an item doesn't
reindex the others.

## Data sources — read existing infra

```hcl
data "aws_ami" "ubuntu" {
  most_recent = true
  owners      = ["099720109477"]
  filter { name = "name"  values = ["ubuntu/images/*-22.04-*"] }
}
# reference: data.aws_ami.ubuntu.id
```

Built-in functions (`merge`, `lookup`, `length`, `cidrsubnet`…) shape values.

**Next:** test what you've learned.

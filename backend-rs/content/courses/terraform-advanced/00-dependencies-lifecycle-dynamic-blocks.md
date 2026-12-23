# Dependencies, lifecycle & dynamic blocks

## Explicit dependencies

Terraform infers order from references; when there's no reference but order
still matters, force it:

```hcl
resource "aws_instance" "app" {
  # ...
  depends_on = [aws_iam_role_policy.app]
}
```

## lifecycle — control replace/destroy

```hcl
resource "aws_instance" "app" {
  lifecycle {
    create_before_destroy = true   # avoid downtime on replacement
    prevent_destroy       = true   # guard critical resources
    ignore_changes        = [tags] # don't fight external edits
  }
}
```

## dynamic blocks — generate nested blocks

```hcl
dynamic "ingress" {
  for_each = var.ports
  content {
    from_port = ingress.value
    to_port   = ingress.value
    protocol  = "tcp"
  }
}
```

These give you fine control over how the dependency graph is built and how
resources are replaced.

**Next:** running Terraform in CI/CD.

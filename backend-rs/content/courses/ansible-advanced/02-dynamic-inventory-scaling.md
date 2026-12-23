# Dynamic inventory & scaling

A static inventory file doesn't fit the cloud, where hosts come and go.
**Dynamic inventory** queries the source of truth (AWS, GCP, Azure, k8s) at run
time via an inventory plugin:

```yaml
# aws_ec2.yml
plugin: amazon.aws.aws_ec2
regions: [us-east-1]
keyed_groups:
  - key: tags.Role        # group hosts by their Role tag
```

```bash
ansible-inventory -i aws_ec2.yml --graph
```

## Scaling execution

- **Strategies**: `free` lets hosts run independently (vs the default `linear`
  lockstep); `forks` controls parallelism.
- **`serial`** does rolling updates — N hosts at a time — so a bad change
  doesn't hit the whole fleet:

```yaml
- hosts: web
  serial: 2          # two at a time
```

- **`delegate_to`** runs a task on a different host (e.g. update a load
  balancer); **`async`** runs long tasks without blocking.

**Next:** testing and CI.

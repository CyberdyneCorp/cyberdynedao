# What is Ansible?

**Ansible** automates configuration — installing packages, editing files,
starting services — across many machines at once. Its big selling point:
**agentless**. It connects over plain **SSH** (WinRM on Windows), so there's
nothing to install on the managed hosts.

```mermaid
flowchart LR
  CN[Control node: ansible] -->|SSH| H1[web1]
  CN -->|SSH| H2[web2]
  CN -->|SSH| H3[db1]
```

- A **control node** (your laptop / CI) pushes changes out.
- **Managed nodes** just need SSH + Python.
- Configuration is described in **YAML** — readable, version-controlled.

Crucially, Ansible aims to be **idempotent**: running a playbook twice leaves
the system in the same state — it only changes what isn't already correct.

**Next:** playbooks and modules.

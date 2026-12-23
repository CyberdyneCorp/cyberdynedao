# Testing, CI & collections

## Lint and dry-run

```bash
ansible-lint site.yml                 # best-practice linting
ansible-playbook site.yml --check     # dry run: report changes, make none
ansible-playbook site.yml --check --diff
```

`--check` plus an **idempotence test** (run twice; the second run must report
zero `changed`) is the core quality gate for automation.

## Molecule — test roles

**Molecule** spins up a container/VM, applies a role, and asserts the result —
so roles are tested like software:

```bash
molecule test    # create -> converge -> idempotence -> verify -> destroy
```

Wire `ansible-lint` + `molecule` into CI so every change to a role is verified.

## Collections

Modules now ship in **collections** (`ansible.builtin`, `community.general`,
`amazon.aws`), versioned and installed via Galaxy:

```bash
ansible-galaxy collection install community.general
```

For teams, **AWX / Ansible Automation Platform** adds a UI, scheduling, RBAC and
audit on top.

**Next:** test what you've learned.

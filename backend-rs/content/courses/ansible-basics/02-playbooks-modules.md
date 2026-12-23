# Playbooks & modules

A **playbook** is a YAML file of **plays**, each running a list of **tasks** on
a set of hosts. Each task calls a **module** (the unit of work).

```yaml
- name: Set up web servers
  hosts: web
  become: true                # run with sudo
  tasks:
    - name: Install nginx
      ansible.builtin.apt:
        name: nginx
        state: present

    - name: Ensure nginx is running
      ansible.builtin.service:
        name: nginx
        state: started
        enabled: true
```

```bash
ansible-playbook -i inventory.ini site.yml
```

- Modules (`apt`, `copy`, `template`, `service`, `user`…) are **declarative**:
  you state the desired result, not the commands.
- `state: present` / `started` is idempotent — already installed/running tasks
  report **ok**, not **changed**.

**Next:** inventory and ad-hoc commands.

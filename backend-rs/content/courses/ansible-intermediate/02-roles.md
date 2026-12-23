# Roles

A **role** packages tasks, variables, templates, files and handlers into a
reusable, standard directory layout — the unit of sharing in Ansible.

```text
roles/
  nginx/
    tasks/main.yml
    handlers/main.yml
    templates/nginx.conf.j2
    defaults/main.yml      # default variables
    vars/main.yml
```

Use a role from a play:

```yaml
- hosts: web
  become: true
  roles:
    - nginx
    - { role: app, app_port: 9000 }   # with variables
```

- `defaults/` holds overridable defaults; `tasks/main.yml` is the entry point.
- Share and reuse community roles via **Ansible Galaxy**:

```bash
ansible-galaxy role install geerlingguy.nginx
```

Roles keep playbooks short and make automation composable across projects.

**Next:** conditionals, loops, and error handling.

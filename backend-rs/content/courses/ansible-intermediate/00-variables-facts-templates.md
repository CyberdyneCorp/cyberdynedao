# Variables, facts & templates

## Variables

Define them in the play, in `group_vars/`, `host_vars/`, or pass with `-e`:

```yaml
vars:
  app_port: 8080
tasks:
  - debug:
      msg: "listening on {{ app_port }}"   # {{ }} is Jinja2
```

## Facts

Ansible auto-gathers **facts** about each host (OS, IP, CPU…) — use them in
conditionals and templates: `ansible_facts['os_family']`,
`ansible_default_ipv4.address`.

## Jinja2 templates

The `template` module renders a `.j2` file with variables and copies it to the
host:

```jinja
# nginx.conf.j2
server {
    listen {{ app_port }};
    server_name {{ inventory_hostname }};
}
```

```yaml
- name: Deploy nginx config
  ansible.builtin.template:
    src: nginx.conf.j2
    dest: /etc/nginx/nginx.conf
  notify: restart nginx          # triggers a handler
```

**Next:** packaging it all into roles.

# Conditionals, loops & handlers

## when — run tasks conditionally

```yaml
- name: Install apache (Debian only)
  ansible.builtin.apt: { name: apache2, state: present }
  when: ansible_facts['os_family'] == "Debian"
```

## loop — repeat a task

```yaml
- name: Create users
  ansible.builtin.user: { name: "{{ item }}" }
  loop: [ada, bob, cara]
```

## Handlers — run once, at the end, only if notified

```yaml
tasks:
  - template: { src: nginx.conf.j2, dest: /etc/nginx/nginx.conf }
    notify: restart nginx
handlers:
  - name: restart nginx
    ansible.builtin.service: { name: nginx, state: restarted }
```

## block / rescue — error handling

```yaml
- block:
    - command: /opt/risky.sh
  rescue:
    - debug: { msg: "it failed, rolling back" }
```

Use **tags** (`--tags deploy`) to run only part of a playbook.

**Next:** test what you've learned.

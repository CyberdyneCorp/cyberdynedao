# Inventory & ad-hoc commands

The **inventory** lists the hosts you manage, organised into groups:

```ini
[web]
web1.example.com
web2.example.com

[db]
db1.example.com

[prod:children]
web
db
```

Playbooks target a group via `hosts: web`.

## Ad-hoc commands

For one-off actions you don't need a playbook — run a module directly:

```bash
ansible all -i inventory.ini -m ping             # connectivity check
ansible web -m apt -a "name=curl state=present" --become
ansible all -m shell -a "uptime"
```

`-m` picks the module, `-a` passes arguments. Use ad-hoc for quick checks;
write playbooks for anything you'll repeat.

**Next:** test what you've learned.

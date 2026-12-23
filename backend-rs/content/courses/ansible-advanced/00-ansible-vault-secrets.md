# Ansible Vault & secrets

Playbooks often need passwords, API keys, certificates — which must **not** sit
in plaintext in git. **Ansible Vault** encrypts them.

```bash
ansible-vault create secrets.yml         # create encrypted file
ansible-vault edit secrets.yml           # edit in place
ansible-vault encrypt group_vars/prod/vault.yml
```

Encrypted vars are used transparently when you supply the key at run time:

```bash
ansible-playbook site.yml --ask-vault-pass
ansible-playbook site.yml --vault-password-file ~/.vault_pass
```

You can even encrypt a **single value** inline:

```yaml
db_password: !vault |
  $ANSIBLE_VAULT;1.1;AES256
  6536...
```

Convention: keep public vars in `vars.yml` and secret ones in an encrypted
`vault.yml`, referenced from the same group.

**Next:** dynamic inventory and scaling.

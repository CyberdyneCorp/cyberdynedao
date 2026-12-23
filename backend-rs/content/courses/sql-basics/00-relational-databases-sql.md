# Relational databases & SQL

A **relational database** stores data in **tables** — rows (records) and
columns (fields), like a strict spreadsheet. **SQL** (Structured Query
Language) is how you talk to it.

```text
users
 id | name | age | city
----+------+-----+--------
  1 | Ada  |  36 | London
  2 | Bob  |  40 | Berlin
```

- A **schema** defines each table's columns and their **types** (`INTEGER`,
  `TEXT`, `DATE`…).
- Each row should have a unique **primary key** (often `id`).
- SQL is **declarative**: you say *what* you want, not *how* to fetch it — the
  database's query planner figures that out.

```sql
SELECT name, city FROM users WHERE age > 30;
```

Keywords are conventionally UPPERCASE; statements end with `;`.

**Next:** querying data with SELECT.

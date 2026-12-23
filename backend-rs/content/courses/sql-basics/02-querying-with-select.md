# Querying with SELECT

`SELECT` reads rows. The clauses run in a logical order: filter, then sort,
then limit.

```sql
SELECT name, age          -- which columns (* = all)
FROM users                -- which table
WHERE city = 'London'     -- filter rows
ORDER BY age DESC         -- sort
LIMIT 10;                 -- cap the results
```

## Common pieces

```sql
SELECT DISTINCT city FROM users;           -- unique values
SELECT * FROM users WHERE age BETWEEN 30 AND 40;
SELECT * FROM users WHERE name LIKE 'A%';  -- starts with A
SELECT * FROM users WHERE city IN ('London', 'Berlin');
SELECT * FROM users WHERE city IS NULL;    -- use IS NULL, not = NULL
```

Combine conditions with `AND` / `OR`. Strings go in single quotes; `%` is the
wildcard for `LIKE`.

**Next:** changing data and creating tables.

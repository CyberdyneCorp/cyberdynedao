# Joins

Real schemas split data across tables and link them with **foreign keys**. A
**join** stitches them back together.

```text
users(id, name)        orders(id, user_id, total)
```

```sql
SELECT u.name, o.total
FROM users AS u
JOIN orders AS o ON o.user_id = u.id;   -- INNER JOIN (matches only)
```

| Join | Returns |
|------|---------|
| `INNER JOIN` | only rows that match in both tables |
| `LEFT JOIN` | all left rows; NULLs where the right has no match |
| `RIGHT JOIN` | all right rows; NULLs on the left |

```sql
-- every user, even those with no orders:
SELECT u.name, o.total
FROM users u
LEFT JOIN orders o ON o.user_id = u.id;
```

Table aliases (`u`, `o`) keep multi-table queries readable.

**Next:** summarising with aggregation.

# Beyond standard SQL

## JSONB

Store and query JSON natively:

```sql
SELECT payload->>'email' AS email      -- ->> gets text
FROM events
WHERE payload->'meta'->>'plan' = 'pro';
```

## Upsert (insert or update)

```sql
INSERT INTO users (id, name) VALUES (1, 'Ada')
ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name;
```

## CTEs — readable building blocks

`WITH` names a subquery so complex queries read top-to-bottom:

```sql
WITH big_spenders AS (
    SELECT user_id, SUM(total) AS spent
    FROM orders GROUP BY user_id HAVING SUM(total) > 1000
)
SELECT u.name, b.spent FROM big_spenders b JOIN users u ON u.id = b.user_id;
```

## Window functions

Compute across rows **without collapsing** them (unlike GROUP BY):

```sql
SELECT name, city,
       RANK() OVER (PARTITION BY city ORDER BY age DESC) AS rank_in_city
FROM users;
```

**Next:** performance and integrity.

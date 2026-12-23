# Subqueries, indexes & transactions

## Subqueries

A query inside a query:

```sql
SELECT name FROM users
WHERE id IN (SELECT user_id FROM orders WHERE total > 100);
```

## Indexes — speed

An **index** is a lookup structure that makes `WHERE`/`JOIN` on a column fast
(at the cost of slightly slower writes):

```sql
CREATE INDEX idx_orders_user ON orders(user_id);
```

Index the columns you filter and join on; don't index everything.

## Transactions — all-or-nothing

Group statements so they succeed or fail together (**ACID**):

```sql
BEGIN;
UPDATE accounts SET balance = balance - 100 WHERE id = 1;
UPDATE accounts SET balance = balance + 100 WHERE id = 2;
COMMIT;   -- or ROLLBACK to undo everything
```

If anything fails before `COMMIT`, `ROLLBACK` leaves the data untouched — no
half-finished transfers.

**Next:** test what you've learned.

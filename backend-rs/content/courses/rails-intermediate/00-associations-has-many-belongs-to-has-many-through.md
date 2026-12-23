# Associations: has_many, belongs_to, has_many :through

Real apps have **related** data. Active Record **associations** declare those
relationships so you can navigate them with method calls instead of SQL joins.

## The one-to-many pair

A blog post has many comments; each comment belongs to one post.

```ruby
# app/models/post.rb
class Post < ApplicationRecord
  has_many :comments, dependent: :destroy
end

# app/models/comment.rb
class Comment < ApplicationRecord
  belongs_to :post
end
```

The `belongs_to` side owns the **foreign key**. Add it in a migration:

```ruby
class CreateComments < ActiveRecord::Migration[7.1]
  def change
    create_table :comments do |t|
      t.references :post, null: false, foreign_key: true   # adds post_id + index
      t.text :body
      t.timestamps
    end
  end
end
```

Now navigation is trivial:

```ruby
post = Post.first
post.comments              # all comments for this post
post.comments.create(body: "Nice!")
comment.post               # back to the parent
```

## Many-to-many with has_many :through

A doctor has many patients through appointments, and vice versa. The **join
model** carries the relationship (and any extra columns, like the appointment
time):

```ruby
class Doctor < ApplicationRecord
  has_many :appointments
  has_many :patients, through: :appointments
end

class Appointment < ApplicationRecord
  belongs_to :doctor
  belongs_to :patient
end

class Patient < ApplicationRecord
  has_many :appointments
  has_many :doctors, through: :appointments
end
```

```mermaid
erDiagram
  DOCTOR ||--o{ APPOINTMENT : has
  PATIENT ||--o{ APPOINTMENT : has
  DOCTOR {
    int id
    string name
  }
  PATIENT {
    int id
    string name
  }
  APPOINTMENT {
    int id
    int doctor_id
    int patient_id
    datetime scheduled_at
  }
```

```ruby
doctor.patients            # everyone this doctor sees, via appointments
patient.doctors            # the reverse, for free
```

> **`dependent:` matters.** `has_many :comments, dependent: :destroy` deletes a
> post's comments when the post is destroyed; without it you orphan rows. Prefer
> `has_many :through` over the older `has_and_belongs_to_many` so the join table
> is a real model you can extend.

**Next:** keeping data correct with validations and callbacks.

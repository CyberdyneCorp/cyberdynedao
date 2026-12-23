# Validations & callbacks

**Validations** keep bad data out of the database. They run automatically on
`save`, `create`, and `update`, and populate an `errors` object when they fail.

```ruby
class User < ApplicationRecord
  validates :email, presence: true,
                    uniqueness: { case_sensitive: false },
                    format: { with: URI::MailTo::EMAIL_REGEXP }
  validates :name, presence: true, length: { minimum: 2, maximum: 50 }
  validates :age, numericality: { greater_than_or_equal_to: 0 }, allow_nil: true
end
```

Checking the result:

```ruby
user = User.new(email: "")
user.save                  #=> false (validation failed)
user.valid?                #=> false
user.errors.full_messages  #=> ["Email can't be blank", "Name can't be blank"]

user.save!                 # the bang version raises on failure
```

`save` returns `true`/`false`; the bang versions (`save!`, `create!`) raise
`ActiveRecord::RecordInvalid`. Use the bang form when failure is exceptional.

## Custom validations

```ruby
class Event < ApplicationRecord
  validate :ends_after_it_starts

  private

  def ends_after_it_starts
    return if ends_at.blank? || starts_at.blank?
    errors.add(:ends_at, "must be after the start time") if ends_at <= starts_at
  end
end
```

## Callbacks: hooks in the lifecycle

**Callbacks** run code at points in an object's life - before validation, before
save, after create, and so on.

```mermaid
flowchart LR
  New["new / build"] --> BV["before_validation"]
  BV --> Valid["validations"]
  Valid --> BS["before_save"]
  BS --> Write["INSERT / UPDATE"]
  Write --> AS["after_save"]
  AS --> AC["after_commit"]
```

```ruby
class User < ApplicationRecord
  before_validation :normalize_email
  after_create_commit :send_welcome_email

  private

  def normalize_email
    self.email = email.to_s.strip.downcase
  end

  def send_welcome_email
    WelcomeMailer.with(user: self).welcome.deliver_later
  end
end
```

> **Use callbacks sparingly.** They're great for normalising data
> (`before_validation`), but heavy side effects (emails, external APIs) hidden in
> callbacks make models hard to reason about. Prefer `after_commit` for side
> effects so they only fire once the transaction actually succeeds, and consider
> moving complex logic into a service object.

**Next:** safely accepting user input - strong parameters and forms.

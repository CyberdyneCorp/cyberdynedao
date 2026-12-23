# Authentication: has_secure_password & sessions

Authentication answers "who is this user?" Rails gives you the cryptographic
pieces to build it yourself with **`has_secure_password`**, backed by **sessions**
for staying logged in.

## Storing passwords safely

Never store plaintext passwords. `has_secure_password` hashes them with **bcrypt**
and gives you an `authenticate` method.

```ruby
# Gemfile
gem "bcrypt"
```

```ruby
# A migration adds a password_digest column (note the name):
# bin/rails g migration AddPasswordDigestToUsers password_digest:string

class User < ApplicationRecord
  has_secure_password           # requires a password_digest column

  validates :email, presence: true, uniqueness: { case_sensitive: false }
end
```

```ruby
user = User.create(email: "a@b.com", password: "secret", password_confirmation: "secret")
user.authenticate("wrong")     #=> false
user.authenticate("secret")    #=> the user (truthy)
```

`password` and `password_confirmation` are virtual attributes; only the bcrypt
**digest** is ever stored.

## Sessions: staying logged in

A **session** is per-user server-side state keyed by an encrypted cookie. Log a
user in by storing their id; log out by clearing it.

```ruby
class SessionsController < ApplicationController
  def create
    user = User.find_by(email: params[:email].to_s.downcase)
    if user&.authenticate(params[:password])
      session[:user_id] = user.id          # logged in
      redirect_to root_path, notice: "Welcome back!"
    else
      flash.now[:alert] = "Invalid email or password"
      render :new, status: :unprocessable_entity
    end
  end

  def destroy
    session.delete(:user_id)               # logged out
    redirect_to root_path
  end
end
```

A helper exposes the current user everywhere:

```ruby
class ApplicationController < ActionController::Base
  helper_method :current_user

  private

  def current_user
    @current_user ||= User.find_by(id: session[:user_id])
  end

  def require_login
    redirect_to login_path, alert: "Please sign in" unless current_user
  end
end
```

```mermaid
flowchart LR
  Login["POST /login (email, password)"] --> Auth["user.authenticate(password)"]
  Auth -->|ok| Session["session[:user_id] = user.id"]
  Session --> Cookie["encrypted session cookie"]
  Cookie --> Next["current_user on every request"]
```

> **Roll your own only to learn it.** In production most teams reach for
> **Devise** (or Rails 8's built-in authentication generator), which bundles
> sign-up, password reset, lockout, and confirmation. But knowing the
> `has_secure_password` + `session` mechanism underneath makes those gems far
> less mysterious.

**Next:** asking the database good questions - querying.

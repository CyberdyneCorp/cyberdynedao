# Creating an app: rails new & the directory layout

Rails ships as a gem. Once installed (`gem install rails`), one command
scaffolds an entire working application.

```bash
# Create a new app (Rails 7+ uses importmaps + Hotwire by default)
rails new blog
cd blog

# Boot the development server on http://localhost:3000
bin/rails server         # or: bin/rails s
```

`rails new blog --css=tailwind --database=postgresql` customises the stack;
`--api` produces a slim API-only app (covered in the Advanced course).

## The directory layout

```mermaid
flowchart TD
  ROOT["blog/"] --> APP["app/ — your code"]
  ROOT --> CONFIG["config/ — routes, env, credentials"]
  ROOT --> DB["db/ — migrations & schema"]
  ROOT --> BIN["bin/ — rails, rake, setup"]
  ROOT --> TEST["test/ — tests"]
  APP --> MODELS["models/"]
  APP --> VIEWS["views/"]
  APP --> CONTROLLERS["controllers/"]
  APP --> HELPERS["helpers/"]
```

The folders you live in:

| Path | What goes here |
|------|----------------|
| `app/models/` | Active Record models (one per table) |
| `app/controllers/` | Controllers and their actions |
| `app/views/` | ERB templates, organised by controller |
| `app/helpers/` | View helper methods |
| `app/jobs/` | Background jobs (Active Job) |
| `config/routes.rb` | URL → controller mapping |
| `config/database.yml` | Database connection settings |
| `db/migrate/` | Timestamped migration files |
| `Gemfile` | Your dependencies (gems) |

## Adding a gem

```ruby
# Gemfile
gem "pg"                 # PostgreSQL driver
gem "puma"               # the web server

group :development, :test do
  gem "rspec-rails"
end
```

```bash
bundle install           # install everything in the Gemfile
```

> **Convention in action:** you didn't configure where models or views go -
> Rails already knows. `bin/rails` (the binstub) runs the project-local Rails
> so everyone on the team uses the same version.

**Next:** the M in MVC - Active Record models and migrations.

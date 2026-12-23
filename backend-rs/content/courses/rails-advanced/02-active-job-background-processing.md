# Active Job & background processing

Slow work - sending email, calling an API, resizing an image - should never
block an HTTP response. **Active Job** is Rails' queuing abstraction; you write
the job once and run it on a backend like **Sidekiq**, GoodJob, or Solid Queue.

## Defining and enqueuing a job

```ruby
# bin/rails g job ProcessUpload
class ProcessUploadJob < ApplicationJob
  queue_as :default

  retry_on Net::OpenTimeout, wait: :polynomially_longer, attempts: 5
  discard_on ActiveJob::DeserializationError

  def perform(upload_id)
    upload = Upload.find(upload_id)
    upload.process!            # the slow part — runs off the web request
  end
end
```

```ruby
# Enqueue it (returns immediately, work happens later):
ProcessUploadJob.perform_later(upload.id)

# Or schedule it:
ProcessUploadJob.set(wait: 5.minutes).perform_later(upload.id)
```

> **Pass ids, not objects.** Jobs are serialised to the queue; pass `upload.id`
> and look it up in `perform`, so the worker reads fresh data (Active Job's
> GlobalID does this for you when you pass a record, but ids are explicit and safe).

## The flow

```mermaid
flowchart LR
  Req["controller action"] --> Enq["Job.perform_later(id)"]
  Enq --> Queue[("Redis queue")]
  Queue --> Worker["Sidekiq worker process"]
  Worker --> Perform["job.perform — the slow work"]
  Req -->|responds immediately| User["user"]
```

## Wiring up Sidekiq

```ruby
# Gemfile
gem "sidekiq"
```

```ruby
# config/application.rb
config.active_job.queue_adapter = :sidekiq
```

```bash
# Sidekiq needs Redis; run a worker process alongside your web server:
bundle exec sidekiq
```

Common Active Job uses: `deliver_later` for mailers (it enqueues a job),
scheduled cleanups, webhooks, and any third-party API call.

> **Idempotency wins.** A job can run twice (retries, crashes). Write `perform`
> so running it again is harmless - check "already done?" before doing the work,
> or use a unique lock. Monitor the queue (Sidekiq's web UI) so backlogs don't
> hide.

**Next:** pushing updates to the browser in realtime - Hotwire.

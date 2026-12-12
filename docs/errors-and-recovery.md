# Handle failures, retries, and webhooks

HTTP failures expose the status, service code, reason, details, and request ID through `Error::Api`. For field validation failures, `api.field_issues()` yields the Service’s `(field, reason)` pairs. Invalid skill policy is HTTP 422 (`invalid_skill_policy`). A stale ETag returns 412; re-read the resource, reconsider the update, and explicitly send a new request. Transport failures and invalid response shapes are distinct errors. `Error::UnknownOutcome { idempotency_key, .. }` identifies a request that may have changed Service state before the acknowledgement failed. Verify the state or replay the exact intent with the same key.

The SDK allows two retries by default on safe reads, explicitly repeatable POSTs, and keyed POSTs whose request body can be replayed. `Client::builder(url).max_retries(0)` disables them. The SDK does not retry conditional writes, unsupported mutations, or consumed upload streams. Use `.timeout(duration)` to bound the request across attempts and any backoff.

Verify Standard Webhooks with `a13n::webhooks::unwrap(raw_body, headers, secret, Duration::from_secs(300))`. Pass the raw bytes received from Service before parsing or normalizing JSON. Use the returned `delivery_id` as your deduplication key. The decoded event distinguishes Run, RunAttempt, Schedule, and Occurrence deliveries.

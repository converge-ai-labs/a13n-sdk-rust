# Upload assets and edit memory files

`client.assets().upload("notes.txt").await?` creates an `Asset` from a path. With bytes, set `.filename(...)`; `.content_type(...)` overrides the built-in MIME selection. To reuse the intent on a later attempt, supply `.idempotency_key(...)`. The upload uses a deterministic child key and asset creation reuses the same upload ID and filename. Pass an Asset directly through `Input::parts([asset])`, or use `InputPart::from(asset)` to combine it with text.

Read a memory file with `client.memories().handle(memory_id).files().handle("notes/a.md").read().await?`. The file's `.etag()` uses its stable file ID and version, even if the path changes. Supply `.if_match(file.etag())` on a conditional update. For nullable fields, `Patch::Omit` preserves the value, `Patch::Null` clears it, and `Patch::Value(value)` replaces it.

Use the owning ETag on parent version axes: use the Thread for its inbox and mounts, the Organization for its AppPlugins, and the connector Provider for webhook configuration. Restoring a missing memory file is the conditional exception to the general `If-Match` requirement.

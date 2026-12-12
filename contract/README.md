# Pinned Service contract

Service owns the Native HTTP and streaming contracts. This directory contains immutable engineering inputs selected by `source.json`; the SDK does not independently redefine endpoint semantics. The manifest identifies the upstream repository, full commit SHA, and original path for each copied file. Generation and local tests use only these local files and need no upstream checkout or credentials.

The sync selects `proto/a13n-service/openapi.json`, `sdk-overlay.json`, and the Thread, Session, and Realtime stream schemas, plus the API Conventions, Runs, Facts and Delivery, and API specifications. All selected inputs come from the recorded commit. Changing the input set migrates an existing pin; a matching input set with unchanged blobs is a no-op. Sync retires only obsolete files listed in the previous manifest.

`tests/fixtures/item-patches.json` is the byte-for-byte cross-language fixture from `packages/a13n-stream-protocol/tests/fixtures/item-patches.json` at the commit recorded in `source.json`. Tests apply patches from each snapshot cut and compare the typed Items against the fixture's final snapshot.

Review source identity, contract changes, generated diffs and local tests together. Updating the contract does not itself publish an SDK, and generating bindings does not establish complete JSON Schema validation or streaming protocol parity.

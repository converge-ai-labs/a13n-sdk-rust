//! Consolidated integration tests to link and run a single test executable.

#[cfg(feature = "raw")]
#[path = "integration/apps_catalogs.rs"]
mod apps_catalogs;
#[cfg(feature = "raw")]
#[path = "integration/catchup.rs"]
mod catchup;
#[path = "integration/common.rs"]
mod common;
#[cfg(feature = "raw")]
#[path = "integration/coverage.rs"]
mod coverage;
#[cfg(feature = "raw")]
#[path = "integration/current_snapshot.rs"]
mod current_snapshot;
#[cfg(feature = "raw")]
#[path = "integration/desktop_tool_search_context.rs"]
mod desktop_tool_search_context;
#[cfg(feature = "raw")]
#[path = "integration/diagnostics.rs"]
mod diagnostics;
#[cfg(feature = "raw")]
#[path = "integration/display.rs"]
mod display;
#[path = "integration/execution.rs"]
mod execution;
#[cfg(feature = "raw")]
#[path = "integration/generated.rs"]
mod generated;
#[path = "integration/interaction.rs"]
mod interaction;
#[path = "integration/item_patches.rs"]
mod item_patches;
#[cfg(feature = "realtime")]
#[path = "integration/realtime.rs"]
mod realtime;
#[cfg(feature = "raw")]
#[path = "integration/resources.rs"]
mod resources;
#[cfg(feature = "raw")]
#[path = "integration/retry_after.rs"]
mod retry_after;
#[cfg(feature = "raw")]
#[path = "integration/run_listings.rs"]
mod run_listings;
#[cfg(feature = "raw")]
#[path = "integration/service_contract_wire.rs"]
mod service_contract_wire;
#[cfg(feature = "raw")]
#[path = "integration/session_streaming.rs"]
mod session_streaming;
#[cfg(feature = "raw")]
#[path = "integration/streaming.rs"]
mod streaming;
#[path = "integration/wire_unions.rs"]
mod wire_unions;
#[path = "integration/workflows.rs"]
mod workflows;

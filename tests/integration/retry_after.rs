use a13n::{ApiError, Error, raw::retry_delay};
use serde_json::Value;
use std::time::Duration;

fn throttled(header: Option<&str>) -> Error {
    Error::Api(Box::new(ApiError {
        status: 429,
        code: "rate_limited".into(),
        message: String::new(),
        details: Value::Null,
        reason: None,
        request_id: None,
        retry_after: header.map(str::to_owned),
        headers: Default::default(),
    }))
}

#[test]
fn documented_throttle_only_retries_when_the_server_supplies_a_valid_delay() {
    assert_eq!(retry_delay(&throttled(None), 0, true), None);
    assert_eq!(retry_delay(&throttled(Some("invalid")), 0, true), None);
    assert_eq!(
        retry_delay(&throttled(Some("0")), 0, true),
        Some(Duration::ZERO)
    );
    assert_eq!(
        retry_delay(&throttled(None), 0, false),
        Some(Duration::from_millis(100))
    );
}

#[test]
fn retry_after_waits_longer_than_the_budget_are_not_retried_early() {
    let future = (chrono::Utc::now() + chrono::TimeDelta::minutes(5)).to_rfc2822();
    assert_eq!(retry_delay(&throttled(Some(&future)), 0, true), None);
    assert_eq!(retry_delay(&throttled(Some("61")), 0, true), None);
    assert_eq!(
        retry_delay(&throttled(Some("60")), 0, true),
        Some(Duration::from_secs(60))
    );
}

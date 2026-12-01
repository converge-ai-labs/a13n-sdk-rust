use a13n::{Patch, RunOptions, models};
use serde_json::json;

#[test]
fn run_configuration_preserves_omitted_null_and_typed_value() {
    let unset: RunOptions = serde_json::from_value(json!({})).unwrap();
    let cleared: RunOptions =
        serde_json::from_value(json!({"execution":null,"configuration":null})).unwrap();
    assert!(matches!(unset.execution, Patch::Omit));
    assert!(matches!(cleared.execution, Patch::Null));
    assert_eq!(
        serde_json::to_value(cleared).unwrap(),
        json!({"execution":null,"configuration":null})
    );
    let config: models::RunConfiguration =
        serde_json::from_value(json!({"allowed_hosts":[]})).unwrap();
    let options = RunOptions {
        configuration: Box::new(config).into(),
        ..Default::default()
    };
    assert_eq!(
        serde_json::to_value(options).unwrap(),
        json!({"configuration":{"allowed_hosts":[]}})
    );
}

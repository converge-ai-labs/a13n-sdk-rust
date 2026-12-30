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
    for (policy, expected) in [
        (Patch::Omit, json!({"allowed_hosts": []})),
        (
            Patch::Null,
            json!({"allowed_hosts": [], "private_network_access": null}),
        ),
        (
            Patch::Value(models::PrivateNetworkAccess::AllowLocal),
            json!({"allowed_hosts": [], "private_network_access": "allow_local"}),
        ),
    ] {
        let config = models::RunConfiguration {
            allowed_hosts: Patch::Value(Vec::new()),
            private_network_access: policy.clone(),
            ..Default::default()
        };
        let options = RunOptions {
            configuration: Box::new(config).into(),
            ..Default::default()
        };
        let wire = json!({"configuration":expected});
        assert_eq!(serde_json::to_value(options).unwrap(), wire);
        let decoded: RunOptions = serde_json::from_value(wire).unwrap();
        let Patch::Value(config) = decoded.configuration else {
            panic!("expected a configuration object");
        };
        assert_eq!(config.private_network_access, policy);
    }
}

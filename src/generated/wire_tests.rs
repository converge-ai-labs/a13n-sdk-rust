// Generated from raw OpenAPI and stream schemas. Included by tests/integration/wire_unions.rs.
#[test]
fn wire_1() {
    const SITE: &str =
        "openapi.json components schemas AgentConfig-Input properties lazy_environment";
    {
        let wire: serde_json::Value = serde_json::from_str("\"on_demand\"").unwrap();
        let parsed: models::LazyEnvironment = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::LazyEnvironment::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("true").unwrap();
        let parsed: models::LazyEnvironment = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::LazyEnvironment::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_2() {
    const SITE: &str = "openapi.json components schemas AgentConfig-Input properties skill_sync";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"shared\"}").unwrap();
        let parsed: models::SkillSync = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SkillSync::Shared(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SkillSync>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::SkillSync>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"isolated\"}").unwrap();
        let parsed: models::SkillSync = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SkillSync::Isolated(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SkillSync>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::SkillSync>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_3() {
    const SITE: &str = "openapi.json components schemas AgentConfig-Input properties tool_search";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"automatic\": null}").unwrap();
        let parsed: models::AgentToolSearchSelection = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::AgentToolSearchSelection::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"mode\": \"native\", \"sources\": {}}").unwrap();
        let parsed: models::AgentToolSearchSelection = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::AgentToolSearchSelection::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_4() {
    const SITE: &str =
        "openapi.json components schemas AgentConfig-Output properties lazy_environment";
    {
        let wire: serde_json::Value = serde_json::from_str("\"on_demand\"").unwrap();
        let parsed: models::LazyEnvironment = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::LazyEnvironment::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("true").unwrap();
        let parsed: models::LazyEnvironment = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::LazyEnvironment::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_5() {
    const SITE: &str = "openapi.json components schemas AgentConfig-Output properties skill_sync";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"shared\"}").unwrap();
        let parsed: models::SkillSync = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SkillSync::Shared(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SkillSync>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::SkillSync>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"isolated\"}").unwrap();
        let parsed: models::SkillSync = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SkillSync::Isolated(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SkillSync>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::SkillSync>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_6() {
    const SITE: &str = "openapi.json components schemas AgentConfig-Output properties tool_search";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"automatic\": null}").unwrap();
        let parsed: models::AgentToolSearchSelection = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::AgentToolSearchSelection::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"mode\": \"native\", \"sources\": {}}").unwrap();
        let parsed: models::AgentToolSearchSelection = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::AgentToolSearchSelection::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_7() {
    const SITE: &str =
        "openapi.json components schemas AgentOverride-Input properties lazy_environment";
    {
        let wire: serde_json::Value = serde_json::from_str("\"on_demand\"").unwrap();
        let parsed: models::LazyEnvironment1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::LazyEnvironment1::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("true").unwrap();
        let parsed: models::LazyEnvironment1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::LazyEnvironment1::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_8() {
    const SITE: &str =
        "openapi.json components schemas AgentOverride-Input properties skill_sync anyOf 0";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"shared\"}").unwrap();
        let parsed: models::AgentOverrideSkillSync = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::AgentOverrideSkillSync::Shared(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::AgentOverrideSkillSync>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::AgentOverrideSkillSync>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"isolated\"}").unwrap();
        let parsed: models::AgentOverrideSkillSync = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::AgentOverrideSkillSync::Isolated(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::AgentOverrideSkillSync>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::AgentOverrideSkillSync>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_9() {
    const SITE: &str = "openapi.json components schemas AgentOverride-Input properties tool_search";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"automatic\": null}").unwrap();
        let parsed: models::AgentToolSearchSelection = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::AgentToolSearchSelection::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"mode\": \"native\", \"sources\": {}}").unwrap();
        let parsed: models::AgentToolSearchSelection = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::AgentToolSearchSelection::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_10() {
    const SITE: &str =
        "openapi.json components schemas AgentOverride-Output properties lazy_environment";
    {
        let wire: serde_json::Value = serde_json::from_str("\"on_demand\"").unwrap();
        let parsed: models::LazyEnvironment1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::LazyEnvironment1::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("true").unwrap();
        let parsed: models::LazyEnvironment1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::LazyEnvironment1::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_11() {
    const SITE: &str =
        "openapi.json components schemas AgentOverride-Output properties skill_sync anyOf 0";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"shared\"}").unwrap();
        let parsed: models::AgentOverrideSkillSync = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::AgentOverrideSkillSync::Shared(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::AgentOverrideSkillSync>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::AgentOverrideSkillSync>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"isolated\"}").unwrap();
        let parsed: models::AgentOverrideSkillSync = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::AgentOverrideSkillSync::Isolated(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::AgentOverrideSkillSync>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::AgentOverrideSkillSync>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_12() {
    const SITE: &str =
        "openapi.json components schemas AgentOverride-Output properties tool_search";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"automatic\": null}").unwrap();
        let parsed: models::AgentToolSearchSelection = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::AgentToolSearchSelection::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"mode\": \"native\", \"sources\": {}}").unwrap();
        let parsed: models::AgentToolSearchSelection = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::AgentToolSearchSelection::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_13() {
    const SITE: &str = "openapi.json components schemas ApprovalDecision";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"action\": \"approve\"}").unwrap();
        let parsed: models::ApprovalDecision = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ApprovalDecision::Approve(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["action"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::ApprovalDecision>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("action");
        assert!(
            serde_json::from_value::<models::ApprovalDecision>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"action\": \"deny\"}").unwrap();
        let parsed: models::ApprovalDecision = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ApprovalDecision::Deny(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["action"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::ApprovalDecision>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("action");
        assert!(
            serde_json::from_value::<models::ApprovalDecision>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_14() {
    const SITE: &str = "openapi.json components schemas AuthenticationCase properties equals";
    {
        let wire: serde_json::Value = serde_json::from_str("\"value\"").unwrap();
        let parsed: models::Equals = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Equals::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("1").unwrap();
        let parsed: models::Equals = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Equals::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("true").unwrap();
        let parsed: models::Equals = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Equals::AnyOf2(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_15() {
    const SITE: &str = "openapi.json components schemas BrowserBindingInput-Input";
    {
        let wire: serde_json::Value =
            serde_json::from_str("\"upl_00000000000000000000000000000000\"").unwrap();
        let parsed: models::BrowserBindingInput = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::BrowserBindingInput::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"browser_id\": \"upl_00000000000000000000000000000000\", \"preparation\": \"first_use\"}").unwrap();
        let parsed: models::BrowserBindingInput = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::BrowserBindingInput::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_16() {
    const SITE: &str = "openapi.json components schemas BudgetCreate properties limit_amount";
    {
        let wire: serde_json::Value = serde_json::from_str("1.25").unwrap();
        let parsed: models::BudgetLimitAmount = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::BudgetLimitAmount::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("\"value\"").unwrap();
        let parsed: models::BudgetLimitAmount = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::BudgetLimitAmount::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_17() {
    const SITE: &str = "openapi.json components schemas BudgetUpdate properties limit_amount";
    {
        let wire: serde_json::Value = serde_json::from_str("1.25").unwrap();
        let parsed: models::BudgetLimitAmount = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::BudgetLimitAmount::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("\"value\"").unwrap();
        let parsed: models::BudgetLimitAmount = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::BudgetLimitAmount::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_18() {
    const SITE: &str = "openapi.json components schemas CallResult";
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"status\": \"returned\", \"value\": {}}").unwrap();
        let parsed: models::CallResult = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::CallResult::Returned(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["status"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::CallResult>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("value");
        assert!(
            serde_json::from_value::<models::CallResult>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("status");
        assert!(
            serde_json::from_value::<models::CallResult>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"message\": \"value\", \"status\": \"failed\"}").unwrap();
        let parsed: models::CallResult = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::CallResult::Failed(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["status"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::CallResult>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("message");
        assert!(
            serde_json::from_value::<models::CallResult>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("status");
        assert!(
            serde_json::from_value::<models::CallResult>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_19() {
    const SITE: &str = "openapi.json components schemas CollectorStatus properties state";
    {
        let wire: serde_json::Value = serde_json::from_str("\"reload_requested\"").unwrap();
        let parsed: models::collector_status::State = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::collector_status::State::ReloadRequested),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("\"not_selected\"").unwrap();
        let parsed: models::collector_status::State = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::collector_status::State::NotSelected),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_20() {
    const SITE: &str = "openapi.json components schemas ConnectionConfig";
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"url\": \"value\", \"authority\": \"operator\"}").unwrap();
        let parsed: models::ConnectionConfig = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ConnectionConfig::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"actions\": [], \"app\": \"value\", \"setup\": {}}").unwrap();
        let parsed: models::ConnectionConfig = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ConnectionConfig::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_21() {
    const SITE: &str = "openapi.json components schemas ConnectionSelection properties tool_prefix";
    {
        let wire: serde_json::Value = serde_json::from_str("\"value\"").unwrap();
        let parsed: models::ToolPrefix = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ToolPrefix::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("true").unwrap();
        let parsed: models::ToolPrefix = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ToolPrefix::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_22() {
    const SITE: &str = "openapi.json components schemas ConnectorConfig properties tool_prefix";
    {
        let wire: serde_json::Value = serde_json::from_str("\"value\"").unwrap();
        let parsed: models::ToolPrefix1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ToolPrefix1::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("true").unwrap();
        let parsed: models::ToolPrefix1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ToolPrefix1::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_23() {
    const SITE: &str = "openapi.json components schemas CpuLimit";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"kind\": \"unlimited\"}").unwrap();
        let parsed: models::CpuLimit = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::CpuLimit::Unlimited(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::CpuLimit>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::CpuLimit>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"kind\": \"limited\", \"period_usec\": 1, \"quota_usec\": 1}")
                .unwrap();
        let parsed: models::CpuLimit = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::CpuLimit::Limited(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::CpuLimit>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("quota_usec");
        assert!(
            serde_json::from_value::<models::CpuLimit>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::CpuLimit>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_24() {
    const SITE: &str =
        "openapi.json components schemas DiscoverySource properties default_tool_prefix";
    {
        let wire: serde_json::Value = serde_json::from_str("\"value\"").unwrap();
        let parsed: models::DefaultToolPrefix = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::DefaultToolPrefix::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("false").unwrap();
        let parsed: models::DefaultToolPrefix = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::DefaultToolPrefix::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_25() {
    const SITE: &str =
        "openapi.json components schemas DynamicSubagents-Input properties default_thinking";
    {
        let wire: serde_json::Value = serde_json::from_str("\"value\"").unwrap();
        let parsed: models::DefaultThinking = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::DefaultThinking::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("true").unwrap();
        let parsed: models::DefaultThinking = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::DefaultThinking::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_26() {
    const SITE: &str =
        "openapi.json components schemas DynamicSubagents-Output properties default_thinking";
    {
        let wire: serde_json::Value = serde_json::from_str("\"value\"").unwrap();
        let parsed: models::DefaultThinking = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::DefaultThinking::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("true").unwrap();
        let parsed: models::DefaultThinking = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::DefaultThinking::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_27() {
    const SITE: &str = "openapi.json components schemas EgressDestinations";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"public\"}").unwrap();
        let parsed: models::EgressDestinations = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::EgressDestinations::Public(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::EgressDestinations>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::EgressDestinations>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"allowlist\"}").unwrap();
        let parsed: models::EgressDestinations = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::EgressDestinations::Allowlist(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::EgressDestinations>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::EgressDestinations>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_28() {
    const SITE: &str = "openapi.json components schemas EnteredCredential";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"token\": \"value\"}").unwrap();
        let parsed: models::EnteredCredential = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::EnteredCredential::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"headers\": {}}").unwrap();
        let parsed: models::EnteredCredential = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::EnteredCredential::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_29() {
    const SITE: &str = "openapi.json components schemas EnvironmentQuery properties metric";
    {
        let wire: serde_json::Value = serde_json::from_str("\"system_cpu_busy_ratio\"").unwrap();
        let parsed: models::environment_query::Metric = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(
                &parsed,
                models::environment_query::Metric::SystemCpuBusyRatio
            ),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("\"network_received_bytes_per_second\"").unwrap();
        let parsed: models::environment_query::Metric = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(
                &parsed,
                models::environment_query::Metric::NetworkReceivedBytesPerSecond
            ),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_30() {
    const SITE: &str = "openapi.json components schemas ExternalSecretRef properties version";
    {
        let wire: serde_json::Value = serde_json::from_str("1").unwrap();
        let parsed: models::Version = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Version::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("\"value\"").unwrap();
        let parsed: models::Version = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Version::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_31() {
    const SITE: &str = "openapi.json components schemas GeometryChange properties size";
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"height\": 320, \"width\": 320}").unwrap();
        let parsed: models::Size = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Size::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"height\": 321, \"width\": 320}").unwrap();
        let parsed: models::Size = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Size::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_32() {
    const SITE: &str = "openapi.json components schemas IceServer properties urls";
    {
        let wire: serde_json::Value = serde_json::from_str("\"value\"").unwrap();
        let parsed: models::Urls = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Urls::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("[\"value\"]").unwrap();
        let parsed: models::Urls = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Urls::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_33() {
    const SITE: &str = "openapi.json components schemas ItemPage properties items items";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"arguments\": {\"text\": \"value\", \"truncated\": true}, \"ended_at\": null, \"id\": \"value\", \"kind\": \"text_message\", \"ordinal\": 1, \"result\": {\"text\": \"value\", \"truncated\": true}, \"source_truncated\": true, \"source_truncated_fields\": [], \"started_at\": \"2026-09-26T00:00:00Z\", \"state\": \"in_progress\", \"text\": {\"text\": \"value\", \"truncated\": true}, \"tool_call_id\": null, \"tool_name\": null, \"omitted_sections\": []}").unwrap();
        let parsed: models::ItemsInner = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ItemsInner::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"content\": {}, \"first_stream_id\": \"value\", \"id\": \"value\", \"kind\": \"text_message\", \"last_stream_id\": \"value\", \"ordinal\": 1, \"started_at\": \"2026-09-26T00:00:00Z\", \"state\": \"in_progress\", \"content_refs\": {}}").unwrap();
        let parsed: models::ItemsInner = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ItemsInner::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_34() {
    const SITE: &str = "openapi.json components schemas McpConfig properties tool_prefix";
    {
        let wire: serde_json::Value = serde_json::from_str("\"value\"").unwrap();
        let parsed: models::ToolPrefix1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ToolPrefix1::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("true").unwrap();
        let parsed: models::ToolPrefix1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ToolPrefix1::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_35() {
    const SITE: &str = "openapi.json components schemas MemoryLimit";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"kind\": \"unlimited\"}").unwrap();
        let parsed: models::MemoryLimit = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::MemoryLimit::Unlimited(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::MemoryLimit>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::MemoryLimit>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"bytes\": 1, \"kind\": \"limited\"}").unwrap();
        let parsed: models::MemoryLimit = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::MemoryLimit::Limited(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::MemoryLimit>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("bytes");
        assert!(
            serde_json::from_value::<models::MemoryLimit>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::MemoryLimit>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_36() {
    const SITE: &str = "openapi.json components schemas ModelCatalogPage properties items items";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"capabilities\": [], \"context_window_tokens\": null, \"name\": \"value\", \"pricing_available\": true, \"ref\": {\"model\": \"value\", \"provider\": \"value\"}, \"view\": \"compact\", \"omitted_sections\": []}").unwrap();
        let parsed: models::ItemsInner1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ItemsInner1::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"characteristics\": {}, \"identity\": \"value\", \"name\": \"value\", \"pricing\": null, \"pricing_warning\": null, \"provider_name\": \"value\", \"ref\": {\"model\": \"value\", \"provider\": \"value\"}, \"release_date\": \"2026-09-26\", \"model_api\": null}").unwrap();
        let parsed: models::ItemsInner1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ItemsInner1::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_37() {
    const SITE: &str = "openapi.json components schemas OrganizationPolicy properties trigger";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"type\": \"any_change\"}").unwrap();
        let parsed: models::Trigger1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Trigger1::AnyChange(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["type"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Trigger1>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("type");
        assert!(
            serde_json::from_value::<models::Trigger1>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"count\": 1, \"type\": \"change_count\"}").unwrap();
        let parsed: models::Trigger1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Trigger1::ChangeCount(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["type"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Trigger1>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("count");
        assert!(
            serde_json::from_value::<models::Trigger1>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("type");
        assert!(
            serde_json::from_value::<models::Trigger1>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_38() {
    const SITE: &str = "openapi.json components schemas OrganizationTarget";
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"id\": \"value\", \"kind\": \"memory\"}").unwrap();
        let parsed: models::OrganizationTarget = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::OrganizationTarget::Memory(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::OrganizationTarget>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("id");
        assert!(
            serde_json::from_value::<models::OrganizationTarget>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::OrganizationTarget>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"id\": \"value\", \"kind\": \"space\"}").unwrap();
        let parsed: models::OrganizationTarget = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::OrganizationTarget::Space(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::OrganizationTarget>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("id");
        assert!(
            serde_json::from_value::<models::OrganizationTarget>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::OrganizationTarget>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_39() {
    const SITE: &str = "openapi.json components schemas OutputAlternative";
    {
        let wire: serde_json::Value = serde_json::from_str("\"text\"").unwrap();
        let parsed: models::OutputAlternative = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::OutputAlternative::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"kind\": \"structured\", \"name\": \"value\", \"schema\": {}}")
                .unwrap();
        let parsed: models::OutputAlternative = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::OutputAlternative::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_40() {
    const SITE: &str = "openapi.json components schemas OutputDefinition";
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"kind\": \"structured\", \"name\": \"value\", \"schema\": {}}")
                .unwrap();
        let parsed: models::OutputDefinition = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::OutputDefinition::Structured(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::OutputDefinition>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("name");
        assert!(
            serde_json::from_value::<models::OutputDefinition>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::OutputDefinition>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"kind\": \"client_tool\", \"mode\": \"blocking\", \"name\": \"value\", \"schema\": {}}").unwrap();
        let parsed: models::OutputDefinition = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::OutputDefinition::ClientTool(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::OutputDefinition>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("name");
        assert!(
            serde_json::from_value::<models::OutputDefinition>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::OutputDefinition>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_41() {
    const SITE: &str = "openapi.json components schemas PanelQuery";
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"kind\": \"metric\", \"metric\": \"system_cpu_busy_ratio\"}")
                .unwrap();
        let parsed: models::PanelQuery = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::PanelQuery::Metric(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::PanelQuery>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("metric");
        assert!(
            serde_json::from_value::<models::PanelQuery>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::PanelQuery>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"expression\": \"value\", \"kind\": \"promql\", \"source_id\": \"mds_fixture\"}",
        )
        .unwrap();
        let parsed: models::PanelQuery = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::PanelQuery::Promql(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::PanelQuery>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("source_id");
        assert!(
            serde_json::from_value::<models::PanelQuery>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::PanelQuery>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_42() {
    const SITE: &str = "openapi.json components schemas Part";
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"text\": \"value\", \"type\": \"text\"}").unwrap();
        let parsed: models::Part = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Part::Text(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["type"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Part>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("text");
        assert!(
            serde_json::from_value::<models::Part>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("type");
        assert!(
            serde_json::from_value::<models::Part>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"asset_id\": \"upl_00000000000000000000000000000000\", \"type\": \"asset\"}",
        )
        .unwrap();
        let parsed: models::Part = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Part::Asset(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["type"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Part>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("asset_id");
        assert!(
            serde_json::from_value::<models::Part>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("type");
        assert!(
            serde_json::from_value::<models::Part>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"type\": \"url\", \"url\": \"builtin.example\"}").unwrap();
        let parsed: models::Part = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Part::Url(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["type"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Part>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("url");
        assert!(
            serde_json::from_value::<models::Part>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("type");
        assert!(
            serde_json::from_value::<models::Part>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"type\": \"json\", \"value\": {}}").unwrap();
        let parsed: models::Part = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 3: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Part::Json(_)),
            "{SITE} arm 3: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["type"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Part>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("value");
        assert!(
            serde_json::from_value::<models::Part>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("type");
        assert!(
            serde_json::from_value::<models::Part>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_43() {
    const SITE: &str = "openapi.json components schemas PriceComponent-Input properties price";
    {
        let wire: serde_json::Value = serde_json::from_str("1.25").unwrap();
        let parsed: models::Price = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Price::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("\"0.000000123456789\"").unwrap();
        let parsed: models::Price = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Price::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_44() {
    const SITE: &str = "openapi.json components schemas PriceTier-Input properties price";
    {
        let wire: serde_json::Value = serde_json::from_str("1.25").unwrap();
        let parsed: models::Price = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Price::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("\"0.000000123456789\"").unwrap();
        let parsed: models::Price = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Price::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_45() {
    const SITE: &str = "openapi.json components schemas RecipeOverrides properties volumes";
    {
        let wire: serde_json::Value =
            serde_json::from_str("[{\"mount_path\": \"value\", \"volume_id\": \"value\"}]")
                .unwrap();
        let parsed: models::Volumes = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Volumes::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("[{\"mount_path\": \"value\", \"volume_name\": \"value\"}]")
                .unwrap();
        let parsed: models::Volumes = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Volumes::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("[{\"disk_id\": \"value\", \"mount_path\": \"value\"}]").unwrap();
        let parsed: models::Volumes = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Volumes::AnyOf2(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_46() {
    const SITE: &str = "openapi.json components schemas RunEnvironment-Input";
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"mode\": \"fresh\", \"template_id\": \"upl_00000000000000000000000000000000\"}",
        )
        .unwrap();
        let parsed: models::RunEnvironment = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::RunEnvironment::Fresh(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("template_id");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"environment_id\": \"upl_00000000000000000000000000000000\", \"mode\": \"existing\"}").unwrap();
        let parsed: models::RunEnvironment = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::RunEnvironment::Existing(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("environment_id");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"none\"}").unwrap();
        let parsed: models::RunEnvironment = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::RunEnvironment::None(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_47() {
    const SITE: &str = "openapi.json components schemas RunEnvironment-Output";
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"mode\": \"fresh\", \"template_id\": \"upl_00000000000000000000000000000000\"}",
        )
        .unwrap();
        let parsed: models::RunEnvironment = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::RunEnvironment::Fresh(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("template_id");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"environment_id\": \"upl_00000000000000000000000000000000\", \"mode\": \"existing\"}").unwrap();
        let parsed: models::RunEnvironment = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::RunEnvironment::Existing(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("environment_id");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"none\"}").unwrap();
        let parsed: models::RunEnvironment = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::RunEnvironment::None(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_48() {
    const SITE: &str = "openapi.json components schemas RunView properties memory_mounts items";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"access\": \"read\", \"memory_id\": \"upl_00000000000000000000000000000000\", \"name\": \"value\"}").unwrap();
        let parsed: models::RunMemoryMount = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));

        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"access\": \"read\", \"memory_id\": \"upl_00000000000000000000000000000000\", \"name\": \"value\", \"roots\": []}").unwrap();
        let parsed: models::RunMemoryMount = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));

        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_49() {
    const SITE: &str = "openapi.json components schemas RunView properties pending";
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"approvals\": [], \"calls\": []}").unwrap();
        let parsed: models::Pending1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Pending1::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"approvals\": [], \"calls\": [], \"desktop_control_id\": \"value\"}",
        )
        .unwrap();
        let parsed: models::Pending1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Pending1::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_50() {
    const SITE: &str = "openapi.json components schemas SandboxPolicy";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"disabled\"}").unwrap();
        let parsed: models::SandboxPolicy = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SandboxPolicy::Disabled(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SandboxPolicy>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::SandboxPolicy>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"restricted\"}").unwrap();
        let parsed: models::SandboxPolicy = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SandboxPolicy::Restricted(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SandboxPolicy>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::SandboxPolicy>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"filesystem\"}").unwrap();
        let parsed: models::SandboxPolicy = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SandboxPolicy::Filesystem(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SandboxPolicy>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::SandboxPolicy>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_51() {
    const SITE: &str = "openapi.json components schemas SavedTarget";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"store_only\"}").unwrap();
        let parsed: models::SavedTarget = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SavedTarget::StoreOnly(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SavedTarget>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::SavedTarget>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"agent_id\": \"value\", \"mode\": \"new_thread\", \"principal_id\": \"value\"}",
        )
        .unwrap();
        let parsed: models::SavedTarget = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SavedTarget::NewThread(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SavedTarget>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("principal_id");
        assert!(
            serde_json::from_value::<models::SavedTarget>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::SavedTarget>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"agent_id\": \"value\", \"mode\": \"thread\", \"principal_id\": \"value\", \"thread_id\": \"value\"}").unwrap();
        let parsed: models::SavedTarget = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SavedTarget::Thread(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SavedTarget>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("principal_id");
        assert!(
            serde_json::from_value::<models::SavedTarget>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::SavedTarget>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_52() {
    const SITE: &str = "openapi.json components schemas ScheduleRule";
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"expression\": \"value\", \"timezone\": \"value\", \"type\": \"cron\"}",
        )
        .unwrap();
        let parsed: models::ScheduleRule = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ScheduleRule::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"run_at\": \"2026-09-26T00:00:00Z\", \"type\": \"once\"}")
                .unwrap();
        let parsed: models::ScheduleRule = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ScheduleRule::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_53() {
    const SITE: &str = "openapi.json components schemas SessionIsolation";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"native\"}").unwrap();
        let parsed: models::SessionIsolation = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SessionIsolation::Native(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SessionIsolation>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::SessionIsolation>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"backend\": \"boxlite\", \"cpus\": 1, \"image\": \"value\", \"memory_mib\": 128, \"mode\": \"vm\"}").unwrap();
        let parsed: models::SessionIsolation = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SessionIsolation::Vm(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SessionIsolation>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("backend");
        assert!(
            serde_json::from_value::<models::SessionIsolation>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::SessionIsolation>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_54() {
    const SITE: &str = "openapi.json components schemas SkillCreate properties source";
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"kind\": \"upload\", \"upload_id\": \"upl_00000000000000000000000000000000\"}",
        )
        .unwrap();
        let parsed: models::Source = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Source::Upload(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Source>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("upload_id");
        assert!(
            serde_json::from_value::<models::Source>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::Source>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"kind\": \"github\", \"repository\": \"owner/repo\"}").unwrap();
        let parsed: models::Source = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Source::Github(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Source>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("repository");
        assert!(
            serde_json::from_value::<models::Source>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::Source>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_55() {
    const SITE: &str = "openapi.json components schemas SkillManifest properties source";
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"kind\": \"upload\", \"upload_id\": \"upl_00000000000000000000000000000000\"}",
        )
        .unwrap();
        let parsed: models::Source = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Source::Upload(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Source>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("upload_id");
        assert!(
            serde_json::from_value::<models::Source>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::Source>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"kind\": \"github\", \"repository\": \"owner/repo\"}").unwrap();
        let parsed: models::Source = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Source::Github(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Source>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("repository");
        assert!(
            serde_json::from_value::<models::Source>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::Source>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_56() {
    const SITE: &str = "openapi.json components schemas SkillRevisionCreate properties source";
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"kind\": \"upload\", \"upload_id\": \"upl_00000000000000000000000000000000\"}",
        )
        .unwrap();
        let parsed: models::Source = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Source::Upload(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Source>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("upload_id");
        assert!(
            serde_json::from_value::<models::Source>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::Source>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"kind\": \"github\", \"repository\": \"owner/repo\"}").unwrap();
        let parsed: models::Source = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Source::Github(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Source>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("repository");
        assert!(
            serde_json::from_value::<models::Source>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::Source>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_57() {
    const SITE: &str = "openapi.json components schemas SkillRevisionSummary properties source";
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"kind\": \"upload\", \"upload_id\": \"upl_00000000000000000000000000000000\"}",
        )
        .unwrap();
        let parsed: models::Source = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Source::Upload(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Source>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("upload_id");
        assert!(
            serde_json::from_value::<models::Source>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::Source>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"kind\": \"github\", \"repository\": \"owner/repo\"}").unwrap();
        let parsed: models::Source = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Source::Github(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Source>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("repository");
        assert!(
            serde_json::from_value::<models::Source>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::Source>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_58() {
    const SITE: &str = "openapi.json components schemas SkillTrigger";
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"executable\": \"value\", \"kind\": \"shell_command\"}")
                .unwrap();
        let parsed: models::SkillTrigger = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SkillTrigger::ShellCommand(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("executable");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"kind\": \"file_path\", \"path\": \"value\"}").unwrap();
        let parsed: models::SkillTrigger = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SkillTrigger::FilePath(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("path");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"kind\": \"tool\", \"tool_id\": \"value\"}").unwrap();
        let parsed: models::SkillTrigger = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SkillTrigger::Tool(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("tool_id");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"group\": \"value\", \"kind\": \"tool_group\"}").unwrap();
        let parsed: models::SkillTrigger = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 3: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SkillTrigger::ToolGroup(_)),
            "{SITE} arm 3: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("group");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_59() {
    const SITE: &str = "openapi.json components schemas SkillValidate properties source";
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"kind\": \"upload\", \"upload_id\": \"upl_00000000000000000000000000000000\"}",
        )
        .unwrap();
        let parsed: models::Source = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Source::Upload(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Source>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("upload_id");
        assert!(
            serde_json::from_value::<models::Source>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::Source>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"kind\": \"github\", \"repository\": \"owner/repo\"}").unwrap();
        let parsed: models::Source = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Source::Github(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Source>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("repository");
        assert!(
            serde_json::from_value::<models::Source>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::Source>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_60() {
    const SITE: &str = "openapi.json components schemas SpanReadPage properties items items";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"cost_usd\": null, \"duration_ms\": null, \"ended_at\": null, \"error\": {\"text\": \"value\", \"truncated\": true}, \"id\": \"value\", \"kind\": \"value\", \"model\": {\"text\": \"value\", \"truncated\": true}, \"name\": {\"text\": \"value\", \"truncated\": true}, \"parent_id\": null, \"started_at\": \"2026-09-26T00:00:00Z\", \"status\": \"ok\", \"trace_id\": \"value\", \"usage\": {\"text\": \"value\", \"truncated\": true}, \"view\": \"compact\", \"omitted_sections\": []}").unwrap();
        let parsed: models::ItemsInner2 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ItemsInner2::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"cost_usd\": null, \"ended_at\": null, \"id\": \"value\", \"kind\": \"value\", \"level\": null, \"model\": null, \"name\": \"value\", \"parent_id\": null, \"started_at\": \"2026-09-26T00:00:00Z\", \"status\": \"ok\", \"trace_id\": \"value\", \"view\": \"overview\"}").unwrap();
        let parsed: models::ItemsInner2 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ItemsInner2::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"attributes\": {}, \"cost_usd\": null, \"ended_at\": null, \"events\": [], \"id\": \"value\", \"input\": {}, \"kind\": \"value\", \"level\": null, \"links\": [], \"model\": null, \"name\": \"value\", \"output\": {}, \"parent_id\": null, \"resource_attributes\": {}, \"scope\": null, \"source_url\": null, \"started_at\": \"2026-09-26T00:00:00Z\", \"status\": \"ok\", \"status_message\": null, \"trace_id\": \"value\", \"usage\": {}, \"cost_details\": {}}").unwrap();
        let parsed: models::ItemsInner2 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ItemsInner2::AnyOf2(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_61() {
    const SITE: &str = "openapi.json components schemas Target";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"store_only\"}").unwrap();
        let parsed: models::Target = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Target::StoreOnly(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Target>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::Target>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"agent_id\": \"value\", \"mode\": \"new_thread\", \"principal_id\": \"value\", \"session_id\": \"value\"}").unwrap();
        let parsed: models::Target = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Target::NewThread(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Target>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("principal_id");
        assert!(
            serde_json::from_value::<models::Target>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::Target>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"agent_id\": \"value\", \"mode\": \"thread\", \"principal_id\": \"value\", \"thread_id\": \"value\"}").unwrap();
        let parsed: models::Target = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Target::Thread(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Target>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("principal_id");
        assert!(
            serde_json::from_value::<models::Target>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::Target>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_62() {
    const SITE: &str = "openapi.json components schemas ThemeView properties description";
    {
        let wire: serde_json::Value = serde_json::from_str("\"value\"").unwrap();
        let parsed: models::Description1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Description1::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{}").unwrap();
        let parsed: models::Description1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Description1::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_63() {
    const SITE: &str = "openapi.json components schemas ThemeView properties label";
    {
        let wire: serde_json::Value = serde_json::from_str("\"value\"").unwrap();
        let parsed: models::Label = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Label::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{}").unwrap();
        let parsed: models::Label = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Label::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_64() {
    const SITE: &str = "openapi.json components schemas ToolPermissionSetting";
    {
        let wire: serde_json::Value = serde_json::from_str("\"allow\"").unwrap();
        let parsed: models::ToolPermissionSetting = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ToolPermissionSetting::Allow),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("\"inherit\"").unwrap();
        let parsed: models::ToolPermissionSetting = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ToolPermissionSetting::Inherit),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_65() {
    const SITE: &str = "openapi.json components schemas ToolsetKey";
    {
        let wire: serde_json::Value = serde_json::from_str("\"files\"").unwrap();
        let parsed: models::ToolsetKey = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ToolsetKey::Files),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("\"agents\"").unwrap();
        let parsed: models::ToolsetKey = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ToolsetKey::Agents),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_66() {
    const SITE: &str = "openapi.json components schemas TypedQuery properties metric";
    {
        let wire: serde_json::Value = serde_json::from_str("\"system_cpu_busy_ratio\"").unwrap();
        let parsed: models::typed_query::Metric = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::typed_query::Metric::SystemCpuBusyRatio),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("\"network_received_bytes_per_second\"").unwrap();
        let parsed: models::typed_query::Metric = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(
                &parsed,
                models::typed_query::Metric::NetworkReceivedBytesPerSecond
            ),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_67() {
    const SITE: &str = "openapi.json components schemas UsageLimits-Input properties cost_limit";
    {
        let wire: serde_json::Value = serde_json::from_str("1.25").unwrap();
        let parsed: models::CostLimit = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::CostLimit::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("\"0.000000123456789\"").unwrap();
        let parsed: models::CostLimit = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::CostLimit::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_68() {
    const SITE: &str = "openapi.json paths /api/v1/agents/{agent_id}/revisions get responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"items\": [{\"agent_id\": \"value\", \"config\": {\"model\": \"value\"}, \"created_at\": \"2026-09-26T00:00:00Z\", \"created_by_id\": \"value\", \"digest\": \"value\", \"id\": \"value\", \"note\": null, \"number\": 1}], \"next_cursor\": null}").unwrap();
        let parsed: models::ResponseListAgentRevisions = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseListAgentRevisions::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"items\": [{\"agent_id\": \"value\", \"config\": {\"connection_count\": 1, \"model\": \"value\", \"skill_count\": 1, \"subagent_count\": 1, \"toolsets\": []}, \"created_at\": \"2026-09-26T00:00:00Z\", \"digest\": \"value\", \"id\": \"value\", \"is_default\": true, \"note\": {\"text\": \"value\", \"truncated\": true}, \"number\": 1, \"view\": \"compact\"}], \"next_cursor\": null}").unwrap();
        let parsed: models::ResponseListAgentRevisions = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseListAgentRevisions::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_69() {
    const SITE: &str = "openapi.json paths /api/v1/agents/{agent_id}/revisions/{revision_id} get responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"agent_id\": \"value\", \"config\": {\"model\": \"value\"}, \"created_at\": \"2026-09-26T00:00:00Z\", \"created_by_id\": \"value\", \"digest\": \"value\", \"id\": \"value\", \"note\": null, \"number\": 1, \"builtin_instructions\": null}").unwrap();
        let parsed: models::ResponseGetAgentRevision = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetAgentRevision::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"agent_id\": \"value\", \"config\": {\"connection_count\": 1, \"model\": \"value\", \"skill_count\": 1, \"subagent_count\": 1, \"toolsets\": []}, \"created_at\": \"2026-09-26T00:00:00Z\", \"digest\": \"value\", \"id\": \"value\", \"is_default\": true, \"note\": {\"text\": \"value\", \"truncated\": true}, \"number\": 1, \"view\": \"compact\", \"omitted_sections\": []}").unwrap();
        let parsed: models::ResponseGetAgentRevision = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetAgentRevision::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"has_more\": true, \"media_type\": \"text/plain\", \"next_offset\": null, \"offset\": 1, \"representation\": \"fragment\", \"source\": \"value\", \"text\": \"value\", \"total_chars\": 1, \"version\": \"value\", \"match_offset\": null}").unwrap();
        let parsed: models::ResponseGetAgentRevision = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetAgentRevision::AnyOf2(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_70() {
    const SITE: &str = "openapi.json paths /api/v1/connections/{connection_id}/tools/definitions get responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"items\": []}").unwrap();
        let parsed: models::ResponseDefineConnectionTools = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseDefineConnectionTools::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"has_more\": true, \"media_type\": \"text/plain\", \"next_offset\": null, \"offset\": 1, \"representation\": \"fragment\", \"source\": \"value\", \"text\": \"value\", \"total_chars\": 1, \"version\": \"value\", \"match_offset\": null}").unwrap();
        let parsed: models::ResponseDefineConnectionTools = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseDefineConnectionTools::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_71() {
    const SITE: &str = "openapi.json paths /api/v1/connector-providers/{provider_id}/apps/{app}/actions/definitions get responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"items\": []}").unwrap();
        let parsed: models::ResponseDefineConnectorActions = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseDefineConnectorActions::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"has_more\": true, \"media_type\": \"text/plain\", \"next_offset\": null, \"offset\": 1, \"representation\": \"fragment\", \"source\": \"value\", \"text\": \"value\", \"total_chars\": 1, \"version\": \"value\", \"match_offset\": null}").unwrap();
        let parsed: models::ResponseDefineConnectorActions = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseDefineConnectorActions::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_72() {
    const SITE: &str = "openapi.json paths /api/v1/devices/{device_id}/metrics/query post responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"data\": {\"result\": [], \"resultType\": \"matrix\"}, \"status\": \"success\", \"infos\": []}").unwrap();
        let parsed: models::ResponseQueryDeviceMetrics = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseQueryDeviceMetrics::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"history\": {\"available_from\": null, \"available_until\": null, \"resolution_seconds\": 1, \"retention_seconds\": 1, \"series\": [], \"source\": \"temporary\"}, \"observation\": {\"device_id\": \"value\", \"status\": \"waiting\"}, \"source\": \"temporary\", \"export\": null}").unwrap();
        let parsed: models::ResponseQueryDeviceMetrics = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseQueryDeviceMetrics::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_73() {
    const SITE: &str =
        "openapi.json paths /api/v1/environments post requestBody content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"template_id\": \"upl_00000000000000000000000000000000\", \"recipe_overrides\": {}}",
        )
        .unwrap();
        let parsed: models::Body = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Body::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"name\": \"value\", \"provider_id\": \"upl_00000000000000000000000000000000\", \"recipe\": {}}").unwrap();
        let parsed: models::Body = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Body::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"endpoint\": \"value\", \"token\": \"value\"}").unwrap();
        let parsed: models::Body = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Body::AnyOf2(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_74() {
    const SITE: &str = "openapi.json paths /api/v1/environments/{environment_id}/files post requestBody content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"action\": \"list\", \"environment_id\": \"value\", \"path\": \"value\", \"offset\": 1}").unwrap();
        let parsed: models::Body1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Body1::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"action\": \"locate\", \"environment_id\": \"value\", \"path\": \"value\"}",
        )
        .unwrap();
        let parsed: models::Body1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Body1::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"action\": \"read\", \"environment_id\": \"value\", \"path\": \"value\", \"encoding\": \"utf-8\"}").unwrap();
        let parsed: models::Body1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Body1::AnyOf2(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"action\": \"write\", \"binding\": \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\", \"content\": \"value\", \"environment_id\": \"value\", \"path\": \"value\", \"revision\": \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"}").unwrap();
        let parsed: models::Body1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 3: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Body1::AnyOf3(_)),
            "{SITE} arm 3: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_75() {
    const SITE: &str = "openapi.json paths /api/v1/environments/{environment_id}/files post responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"binding\": \"value\", \"entries\": [], \"next_offset\": null}",
        )
        .unwrap();
        let parsed: models::ResponseAccessInstanceFiles = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseAccessInstanceFiles::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"binding\": \"value\", \"content\": \"value\", \"path\": \"value\", \"revision\": \"value\"}").unwrap();
        let parsed: models::ResponseAccessInstanceFiles = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseAccessInstanceFiles::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"binding\": \"value\", \"path\": \"value\"}").unwrap();
        let parsed: models::ResponseAccessInstanceFiles = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseAccessInstanceFiles::AnyOf2(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_76() {
    const SITE: &str = "openapi.json paths /api/v1/environments/{environment_id}/metrics/query post responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"data\": {\"result\": [], \"resultType\": \"matrix\"}, \"status\": \"success\", \"infos\": []}").unwrap();
        let parsed: models::ResponseQueryEnvironmentMetrics = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseQueryEnvironmentMetrics::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"history\": {\"available_from\": null, \"available_until\": null, \"resolution_seconds\": 1, \"retention_seconds\": 1, \"series\": [], \"source\": \"temporary\"}, \"observation\": {\"device_id\": \"value\", \"status\": \"waiting\"}, \"source\": \"temporary\", \"export\": null}").unwrap();
        let parsed: models::ResponseQueryEnvironmentMetrics = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseQueryEnvironmentMetrics::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_77() {
    const SITE: &str = "openapi.json paths /api/v1/metrics-data-sources/{source_id}/query post requestBody content application/json schema";
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"expression\": \"value\", \"kind\": \"instant\"}").unwrap();
        let parsed: models::Body2 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Body2::Instant(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Body2>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("expression");
        assert!(
            serde_json::from_value::<models::Body2>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::Body2>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"end\": 1.25, \"expression\": \"value\", \"kind\": \"range\", \"start\": 1.25, \"step\": 1.25}").unwrap();
        let parsed: models::Body2 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Body2::Range(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Body2>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("start");
        assert!(
            serde_json::from_value::<models::Body2>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::Body2>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_78() {
    const SITE: &str = "openapi.json paths /api/v1/model-catalog get responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"items\": [{\"characteristics\": {}, \"identity\": \"value\", \"name\": \"value\", \"pricing\": null, \"pricing_warning\": null, \"provider_name\": \"value\", \"ref\": {\"model\": \"value\", \"provider\": \"value\"}, \"release_date\": \"2026-09-26\"}], \"status\": \"ready\"}").unwrap();
        let parsed: models::ResponseGetModelCatalog = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetModelCatalog::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"items\": [{\"capabilities\": [], \"context_window_tokens\": null, \"name\": \"value\", \"pricing_available\": true, \"ref\": {\"model\": \"value\", \"provider\": \"value\"}, \"view\": \"compact\"}], \"next_cursor\": null, \"status\": \"ready\"}").unwrap();
        let parsed: models::ResponseGetModelCatalog = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetModelCatalog::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"has_more\": true, \"media_type\": \"text/plain\", \"next_offset\": null, \"offset\": 1, \"representation\": \"fragment\", \"source\": \"value\", \"text\": \"value\", \"total_chars\": 1, \"version\": \"value\", \"match_offset\": null}").unwrap();
        let parsed: models::ResponseGetModelCatalog = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetModelCatalog::AnyOf2(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_79() {
    const SITE: &str = "openapi.json paths /api/v1/runs/{run_id} get responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"agent_id\": \"value\", \"agent_revision_id\": null, \"attempts\": 1, \"cancel_requested_at\": null, \"created_at\": \"2026-09-26T00:00:00Z\", \"current_attempt_id\": null, \"environment_mounts\": [], \"failure\": null, \"id\": \"value\", \"labels\": {}, \"lineage\": \"root\", \"max_attempts\": 1, \"memory_mounts\": [], \"options\": {}, \"output\": null, \"parent_run_id\": null, \"pending\": null, \"principal_id\": \"value\", \"resume\": null, \"resumed_by_id\": null, \"revision_selection\": \"pinned\", \"sealed_at\": null, \"session_id\": \"value\", \"source_entry_id\": null, \"started_at\": null, \"status\": \"accepted\", \"thread_id\": \"value\", \"trigger\": \"realtime\", \"updated_at\": \"2026-09-26T00:00:00Z\", \"usage_at_seal\": null, \"version\": 1, \"wait_reason\": null, \"workspace_id\": \"value\", \"browser_binding\": null}").unwrap();
        let parsed: models::ResponseGetRun = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetRun::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"agent_id\": \"value\", \"agent_name\": null, \"agent_revision_id\": null, \"attempts\": 1, \"created_at\": \"2026-09-26T00:00:00Z\", \"current_attempt_id\": null, \"failure\": null, \"id\": \"value\", \"input\": {\"text\": \"value\", \"truncated\": true}, \"lineage\": \"root\", \"max_attempts\": 1, \"output\": {\"text\": \"value\", \"truncated\": true}, \"parent_run_id\": null, \"principal_id\": \"value\", \"revision_selection\": \"pinned\", \"sealed_at\": null, \"session_id\": \"value\", \"source_entry_id\": null, \"started_at\": null, \"status\": \"accepted\", \"thread_id\": \"value\", \"trigger\": \"realtime\", \"updated_at\": \"2026-09-26T00:00:00Z\", \"usage\": {\"text\": \"value\", \"truncated\": true}, \"version\": 1, \"view\": \"compact\", \"wait_reason\": null, \"workspace_id\": \"value\", \"omitted_sections\": []}").unwrap();
        let parsed: models::ResponseGetRun = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetRun::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"has_more\": true, \"media_type\": \"text/plain\", \"next_offset\": null, \"offset\": 1, \"representation\": \"fragment\", \"source\": \"value\", \"text\": \"value\", \"total_chars\": 1, \"version\": \"value\", \"match_offset\": null}").unwrap();
        let parsed: models::ResponseGetRun = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetRun::AnyOf2(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_80() {
    const SITE: &str = "openapi.json paths /api/v1/runs/{run_id}/agent get responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"config\": {\"model\": \"value\"}, \"definition_id\": \"value\", \"revision\": null, \"source\": \"revision\"}").unwrap();
        let parsed: models::ResponseGetRunAgent = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetRunAgent::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"config\": {\"connection_count\": 1, \"model\": \"value\", \"skill_count\": 1, \"subagent_count\": 1, \"toolsets\": []}, \"connection_ids\": [], \"overridden_paths\": [], \"references_truncated\": true, \"revision_id\": null, \"skill_ids\": [], \"subagent_ids\": [], \"view\": \"compact\", \"omitted_sections\": []}").unwrap();
        let parsed: models::ResponseGetRunAgent = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetRunAgent::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"has_more\": true, \"media_type\": \"text/plain\", \"next_offset\": null, \"offset\": 1, \"representation\": \"fragment\", \"source\": \"value\", \"text\": \"value\", \"total_chars\": 1, \"version\": \"value\", \"match_offset\": null}").unwrap();
        let parsed: models::ResponseGetRunAgent = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetRunAgent::AnyOf2(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_81() {
    const SITE: &str = "openapi.json paths /api/v1/runs/{run_id}/attempts/{attempt_id}/trace get responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"items\": [{\"attributes\": {}, \"cost_usd\": null, \"ended_at\": null, \"events\": [], \"id\": \"value\", \"input\": {}, \"kind\": \"value\", \"level\": null, \"links\": [], \"model\": null, \"name\": \"value\", \"output\": {}, \"parent_id\": null, \"resource_attributes\": {}, \"scope\": null, \"source_url\": null, \"started_at\": \"2026-09-26T00:00:00Z\", \"status\": \"ok\", \"status_message\": null, \"trace_id\": \"value\", \"usage\": {}}], \"next_cursor\": null}").unwrap();
        let parsed: models::ResponseListAttemptSpans = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseListAttemptSpans::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"items\": [{\"cost_usd\": null, \"duration_ms\": null, \"ended_at\": null, \"error\": {\"text\": \"value\", \"truncated\": true}, \"id\": \"value\", \"kind\": \"value\", \"model\": {\"text\": \"value\", \"truncated\": true}, \"name\": {\"text\": \"value\", \"truncated\": true}, \"parent_id\": null, \"started_at\": \"2026-09-26T00:00:00Z\", \"status\": \"ok\", \"trace_id\": \"value\", \"usage\": {\"text\": \"value\", \"truncated\": true}, \"view\": \"compact\"}], \"next_cursor\": null}").unwrap();
        let parsed: models::ResponseListAttemptSpans = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseListAttemptSpans::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_82() {
    const SITE: &str = "openapi.json paths /api/v1/runs/{run_id}/contents/{content_id} get responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"id\": \"value\", \"media_type\": \"text/plain\", \"value\": {}, \"truncated\": true}").unwrap();
        let parsed: models::ResponseGetRunContent = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetRunContent::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"id\": \"value\", \"media_type\": \"value\", \"size_chars\": 1, \"source_truncated\": true, \"value\": {\"text\": \"value\", \"truncated\": true}, \"view\": \"compact\", \"omitted_sections\": []}").unwrap();
        let parsed: models::ResponseGetRunContent = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetRunContent::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"has_more\": true, \"media_type\": \"text/plain\", \"next_offset\": null, \"offset\": 1, \"representation\": \"fragment\", \"source\": \"value\", \"text\": \"value\", \"total_chars\": 1, \"version\": \"value\", \"match_offset\": null}").unwrap();
        let parsed: models::ResponseGetRunContent = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetRunContent::AnyOf2(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_83() {
    const SITE: &str = "openapi.json paths /api/v1/runs/{run_id}/items get responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"complete\": true, \"items\": [{\"content\": {}, \"first_stream_id\": \"value\", \"id\": \"value\", \"kind\": \"text_message\", \"last_stream_id\": \"value\", \"ordinal\": 1, \"started_at\": \"2026-09-26T00:00:00Z\", \"state\": \"in_progress\"}], \"run\": {\"agent_id\": \"value\", \"agent_revision_id\": null, \"attempts\": 1, \"cancel_requested_at\": null, \"created_at\": \"2026-09-26T00:00:00Z\", \"current_attempt_id\": null, \"environment_mounts\": [], \"failure\": null, \"id\": \"value\", \"labels\": {}, \"lineage\": \"root\", \"max_attempts\": 1, \"memory_mounts\": [], \"options\": {}, \"output\": null, \"parent_run_id\": null, \"pending\": null, \"principal_id\": \"value\", \"resume\": null, \"resumed_by_id\": null, \"revision_selection\": \"pinned\", \"sealed_at\": null, \"session_id\": \"value\", \"source_entry_id\": null, \"started_at\": null, \"status\": \"accepted\", \"thread_id\": \"value\", \"trigger\": \"realtime\", \"updated_at\": \"2026-09-26T00:00:00Z\", \"usage_at_seal\": null, \"version\": 1, \"wait_reason\": null, \"workspace_id\": \"value\"}}").unwrap();
        let parsed: models::ResponseListRunItems = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseListRunItems::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"complete\": true, \"items\": [{\"arguments\": {\"text\": \"value\", \"truncated\": true}, \"ended_at\": null, \"id\": \"value\", \"kind\": \"text_message\", \"ordinal\": 1, \"result\": {\"text\": \"value\", \"truncated\": true}, \"source_truncated\": true, \"source_truncated_fields\": [], \"started_at\": \"2026-09-26T00:00:00Z\", \"state\": \"in_progress\", \"text\": {\"text\": \"value\", \"truncated\": true}, \"tool_call_id\": null, \"tool_name\": null}], \"run\": {\"agent_id\": \"value\", \"agent_name\": null, \"agent_revision_id\": null, \"attempts\": 1, \"created_at\": \"2026-09-26T00:00:00Z\", \"current_attempt_id\": null, \"failure\": null, \"id\": \"value\", \"input\": {\"text\": \"value\", \"truncated\": true}, \"lineage\": \"root\", \"max_attempts\": 1, \"output\": {\"text\": \"value\", \"truncated\": true}, \"parent_run_id\": null, \"principal_id\": \"value\", \"revision_selection\": \"pinned\", \"sealed_at\": null, \"session_id\": \"value\", \"source_entry_id\": null, \"started_at\": null, \"status\": \"accepted\", \"thread_id\": \"value\", \"trigger\": \"realtime\", \"updated_at\": \"2026-09-26T00:00:00Z\", \"usage\": {\"text\": \"value\", \"truncated\": true}, \"version\": 1, \"view\": \"compact\", \"wait_reason\": null, \"workspace_id\": \"value\"}, \"view\": \"compact\", \"next_after\": null}").unwrap();
        let parsed: models::ResponseListRunItems = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseListRunItems::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_84() {
    const SITE: &str =
        "openapi.json paths /api/v1/sessions get responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"items\": [{\"auto_recreate_lost_environment\": true, \"cost\": null, \"created_at\": \"2026-09-26T00:00:00Z\", \"created_by_id\": \"value\", \"id\": \"value\", \"labels\": {}, \"last_run_id\": null, \"run_count\": 1, \"unpriced_requests\": 1, \"updated_at\": \"2026-09-26T00:00:00Z\", \"version\": 1, \"workspace_id\": \"value\"}], \"next_cursor\": null}").unwrap();
        let parsed: models::ResponseListSessions = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseListSessions::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"items\": [{\"created_at\": \"2026-09-26T00:00:00Z\", \"id\": \"value\", \"title\": null, \"updated_at\": \"2026-09-26T00:00:00Z\", \"view\": \"compact\", \"workspace_id\": \"value\"}], \"next_cursor\": null}").unwrap();
        let parsed: models::ResponseListSessions = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseListSessions::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_85() {
    const SITE: &str =
        "openapi.json paths /api/v1/threads get responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"items\": [{\"archived_at\": null, \"created_at\": \"2026-09-26T00:00:00Z\", \"current_run_id\": null, \"id\": \"value\", \"labels\": {}, \"last_run_id\": null, \"mcp_headers\": {}, \"origin\": \"new\", \"origin_run_id\": null, \"origin_thread_id\": null, \"origin_tool_call_id\": null, \"session_id\": \"value\", \"subagent\": null, \"updated_at\": \"2026-09-26T00:00:00Z\", \"version\": 1, \"workspace_id\": \"value\"}], \"next_cursor\": null}").unwrap();
        let parsed: models::ResponseListThreads = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseListThreads::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"items\": [{\"created_at\": \"2026-09-26T00:00:00Z\", \"id\": \"value\", \"session_id\": \"value\", \"view\": \"compact\", \"workspace_id\": \"value\"}], \"next_cursor\": null}").unwrap();
        let parsed: models::ResponseListThreads = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseListThreads::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_86() {
    const SITE: &str = "openapi.json paths /api/v1/threads/{thread_id}/environments/{mount_name}/files post requestBody content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"action\": \"list\", \"environment_id\": \"value\", \"path\": \"value\", \"offset\": 1}").unwrap();
        let parsed: models::Body1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Body1::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"action\": \"locate\", \"environment_id\": \"value\", \"path\": \"value\"}",
        )
        .unwrap();
        let parsed: models::Body1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Body1::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"action\": \"read\", \"environment_id\": \"value\", \"path\": \"value\", \"encoding\": \"utf-8\"}").unwrap();
        let parsed: models::Body1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Body1::AnyOf2(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"action\": \"write\", \"binding\": \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\", \"content\": \"value\", \"environment_id\": \"value\", \"path\": \"value\", \"revision\": \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"}").unwrap();
        let parsed: models::Body1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 3: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Body1::AnyOf3(_)),
            "{SITE} arm 3: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_87() {
    const SITE: &str = "openapi.json paths /api/v1/threads/{thread_id}/environments/{mount_name}/files post responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"binding\": \"value\", \"entries\": [], \"next_offset\": null}",
        )
        .unwrap();
        let parsed: models::ResponseAccessMountedFiles = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseAccessMountedFiles::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"binding\": \"value\", \"content\": \"value\", \"path\": \"value\", \"revision\": \"value\"}").unwrap();
        let parsed: models::ResponseAccessMountedFiles = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseAccessMountedFiles::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"binding\": \"value\", \"path\": \"value\"}").unwrap();
        let parsed: models::ResponseAccessMountedFiles = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseAccessMountedFiles::AnyOf2(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_88() {
    const SITE: &str = "openapi.json paths /api/v1/threads/{thread_id}/inbox get responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"items\": [{\"agent_id\": null, \"agent_revision_id\": null, \"assigned_run_id\": null, \"child_run_id\": null, \"created_at\": \"2026-09-26T00:00:00Z\", \"delivery\": \"steer\", \"failure\": null, \"finished_at\": null, \"id\": \"value\", \"incorporated_checkpoint_seq\": null, \"input\": {}, \"kind\": \"message\", \"options\": {}, \"origin_run_id\": null, \"position\": 1, \"principal_id\": \"value\", \"status\": \"pending\", \"thread_id\": \"value\"}], \"next_cursor\": null}").unwrap();
        let parsed: models::ResponseListInbox = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseListInbox::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"items\": [{\"agent_id\": null, \"agent_revision_id\": null, \"assigned_run_id\": null, \"child_run_id\": null, \"created_at\": \"2026-09-26T00:00:00Z\", \"delivery\": \"steer\", \"failure\": null, \"finished_at\": null, \"id\": \"value\", \"input\": {\"text\": \"value\", \"truncated\": true}, \"kind\": \"message\", \"origin_run_id\": null, \"position\": 1, \"principal_id\": \"value\", \"status\": \"pending\", \"thread_id\": \"value\", \"view\": \"compact\"}], \"next_cursor\": null}").unwrap();
        let parsed: models::ResponseListInbox = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseListInbox::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_89() {
    const SITE: &str = "openapi.json paths /api/v1/threads/{thread_id}/inbox/{entry_id} get responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"agent_id\": null, \"agent_revision_id\": null, \"assigned_run_id\": null, \"child_run_id\": null, \"created_at\": \"2026-09-26T00:00:00Z\", \"delivery\": \"steer\", \"failure\": null, \"finished_at\": null, \"id\": \"value\", \"incorporated_checkpoint_seq\": null, \"input\": {}, \"kind\": \"message\", \"options\": {}, \"origin_run_id\": null, \"position\": 1, \"principal_id\": \"value\", \"status\": \"pending\", \"thread_id\": \"value\"}").unwrap();
        let parsed: models::ResponseGetInboxEntry = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetInboxEntry::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"agent_id\": null, \"agent_revision_id\": null, \"assigned_run_id\": null, \"child_run_id\": null, \"created_at\": \"2026-09-26T00:00:00Z\", \"delivery\": \"steer\", \"failure\": null, \"finished_at\": null, \"id\": \"value\", \"input\": {\"text\": \"value\", \"truncated\": true}, \"kind\": \"message\", \"origin_run_id\": null, \"position\": 1, \"principal_id\": \"value\", \"status\": \"pending\", \"thread_id\": \"value\", \"view\": \"compact\", \"omitted_sections\": []}").unwrap();
        let parsed: models::ResponseGetInboxEntry = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetInboxEntry::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"has_more\": true, \"media_type\": \"text/plain\", \"next_offset\": null, \"offset\": 1, \"representation\": \"fragment\", \"source\": \"value\", \"text\": \"value\", \"total_chars\": 1, \"version\": \"value\", \"match_offset\": null}").unwrap();
        let parsed: models::ResponseGetInboxEntry = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetInboxEntry::AnyOf2(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_90() {
    const SITE: &str = "openapi.json paths /api/v1/threads/{thread_id}/tool-executions/{execution_id}/respond post requestBody content application/json schema";
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"status\": \"succeeded\", \"value\": {}}").unwrap();
        let parsed: models::Response = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Response::Succeeded(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["status"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Response>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("value");
        assert!(
            serde_json::from_value::<models::Response>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("status");
        assert!(
            serde_json::from_value::<models::Response>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"error\": \"value\", \"status\": \"failed\"}").unwrap();
        let parsed: models::Response = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Response::Failed(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["status"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Response>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("error");
        assert!(
            serde_json::from_value::<models::Response>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("status");
        assert!(
            serde_json::from_value::<models::Response>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_91() {
    const SITE: &str = "openapi.json paths /api/v1/toolsets/definitions get responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"items\": []}").unwrap();
        let parsed: models::ResponseDefineToolsets = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseDefineToolsets::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"has_more\": true, \"media_type\": \"text/plain\", \"next_offset\": null, \"offset\": 1, \"representation\": \"fragment\", \"source\": \"value\", \"text\": \"value\", \"total_chars\": 1, \"version\": \"value\", \"match_offset\": null}").unwrap();
        let parsed: models::ResponseDefineToolsets = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseDefineToolsets::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_92() {
    const SITE: &str =
        "openapi.json paths /api/v1/traces get responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"items\": [{\"attributes\": {}, \"cost_usd\": null, \"ended_at\": null, \"events\": [], \"id\": \"value\", \"input\": {}, \"kind\": \"value\", \"level\": null, \"links\": [], \"model\": null, \"name\": \"value\", \"output\": {}, \"parent_id\": null, \"resource_attributes\": {}, \"scope\": null, \"source_url\": null, \"started_at\": \"2026-09-26T00:00:00Z\", \"status\": \"ok\", \"status_message\": null, \"trace_id\": \"value\", \"usage\": {}}], \"next_cursor\": null}").unwrap();
        let parsed: models::ResponseListTraces = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseListTraces::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"items\": [{\"cost_usd\": null, \"duration_ms\": null, \"ended_at\": null, \"error\": {\"text\": \"value\", \"truncated\": true}, \"id\": \"value\", \"kind\": \"value\", \"model\": {\"text\": \"value\", \"truncated\": true}, \"name\": {\"text\": \"value\", \"truncated\": true}, \"parent_id\": null, \"started_at\": \"2026-09-26T00:00:00Z\", \"status\": \"ok\", \"trace_id\": \"value\", \"usage\": {\"text\": \"value\", \"truncated\": true}, \"view\": \"compact\"}], \"next_cursor\": null}").unwrap();
        let parsed: models::ResponseListTraces = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseListTraces::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_97() {
    const SITE: &str = "openapi.json paths /api/v1/traces/{trace_id} get responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"attributes\": {}, \"cost_usd\": null, \"ended_at\": null, \"events\": [], \"id\": \"value\", \"input\": {}, \"kind\": \"value\", \"level\": null, \"links\": [], \"model\": null, \"name\": \"value\", \"output\": {}, \"parent_id\": null, \"resource_attributes\": {}, \"scope\": null, \"source_url\": null, \"started_at\": \"2026-09-26T00:00:00Z\", \"status\": \"ok\", \"status_message\": null, \"trace_id\": \"value\", \"usage\": {}, \"cost_details\": {}}").unwrap();
        let parsed: models::ResponseGetTrace = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetTrace::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"cost_usd\": null, \"duration_ms\": null, \"ended_at\": null, \"error\": {\"text\": \"value\", \"truncated\": true}, \"id\": \"value\", \"kind\": \"value\", \"model\": {\"text\": \"value\", \"truncated\": true}, \"name\": {\"text\": \"value\", \"truncated\": true}, \"parent_id\": null, \"started_at\": \"2026-09-26T00:00:00Z\", \"status\": \"ok\", \"trace_id\": \"value\", \"usage\": {\"text\": \"value\", \"truncated\": true}, \"view\": \"compact\", \"omitted_sections\": []}").unwrap();
        let parsed: models::ResponseGetTrace = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetTrace::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"has_more\": true, \"media_type\": \"text/plain\", \"next_offset\": null, \"offset\": 1, \"representation\": \"fragment\", \"source\": \"value\", \"text\": \"value\", \"total_chars\": 1, \"version\": \"value\", \"match_offset\": null}").unwrap();
        let parsed: models::ResponseGetTrace = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseGetTrace::AnyOf2(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_98() {
    const SITE: &str = "openapi.json paths /api/v1/traces/{trace_id}/spans get responses 200 content application/json schema";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"items\": [{\"attributes\": {}, \"cost_usd\": null, \"ended_at\": null, \"events\": [], \"id\": \"value\", \"input\": {}, \"kind\": \"value\", \"level\": null, \"links\": [], \"model\": null, \"name\": \"value\", \"output\": {}, \"parent_id\": null, \"resource_attributes\": {}, \"scope\": null, \"source_url\": null, \"started_at\": \"2026-09-26T00:00:00Z\", \"status\": \"ok\", \"status_message\": null, \"trace_id\": \"value\", \"usage\": {}}], \"next_cursor\": null}").unwrap();
        let parsed: models::ResponseListTraceSpans = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseListTraceSpans::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"items\": [{\"cost_usd\": null, \"duration_ms\": null, \"ended_at\": null, \"error\": {\"text\": \"value\", \"truncated\": true}, \"id\": \"value\", \"kind\": \"value\", \"model\": {\"text\": \"value\", \"truncated\": true}, \"name\": {\"text\": \"value\", \"truncated\": true}, \"parent_id\": null, \"started_at\": \"2026-09-26T00:00:00Z\", \"status\": \"ok\", \"trace_id\": \"value\", \"usage\": {\"text\": \"value\", \"truncated\": true}, \"view\": \"compact\"}], \"next_cursor\": null}").unwrap();
        let parsed: models::ResponseListTraceSpans = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ResponseListTraceSpans::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_99() {
    use a13n::OverlayItem;
    {
        let wire: serde_json::Value = serde_json::from_str("{\"id\": \"value\", \"kind\": \"arrow\", \"label\": null, \"tone\": \"accent\", \"x1\": 1, \"x2\": 1, \"y1\": 1, \"y2\": 1}").unwrap();
        let parsed: OverlayItem = serde_json::from_value(wire.clone()).unwrap();
        assert!(matches!(&parsed, OverlayItem::Arrow(_)));
        assert_eq!(serde_json::to_value(parsed).unwrap(), wire);
        let standalone: a13n::OverlayArrow = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(serde_json::to_value(standalone).unwrap(), wire);
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("kind");
        assert!(serde_json::from_value::<OverlayItem>(absent.clone()).is_err());
        assert!(serde_json::from_value::<a13n::OverlayArrow>(absent).is_err());
        let mut unknown = wire.clone();
        unknown["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(serde_json::from_value::<OverlayItem>(unknown).is_err());
        let mut wrong = wire;
        wrong["kind"] = serde_json::json!("point");
        assert!(serde_json::from_value::<a13n::OverlayArrow>(wrong).is_err());
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"height\": 1, \"id\": \"value\", \"kind\": \"box\", \"label\": null, \"tone\": \"accent\", \"width\": 1, \"x\": 1, \"y\": 1}").unwrap();
        let parsed: OverlayItem = serde_json::from_value(wire.clone()).unwrap();
        assert!(
            matches!(&parsed, OverlayItem::Shape(shape) if shape.kind == a13n::OverlayShapeKind::Box)
        );
        assert_eq!(serde_json::to_value(parsed).unwrap(), wire);
        let standalone: a13n::OverlayShape = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(serde_json::to_value(standalone).unwrap(), wire);
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("kind");
        assert!(serde_json::from_value::<OverlayItem>(absent.clone()).is_err());
        assert!(serde_json::from_value::<a13n::OverlayShape>(absent).is_err());
        let mut unknown = wire.clone();
        unknown["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(serde_json::from_value::<OverlayItem>(unknown).is_err());
        let mut wrong = wire;
        wrong["kind"] = serde_json::json!("point");
        assert!(serde_json::from_value::<a13n::OverlayShape>(wrong).is_err());
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"height\": 1, \"id\": \"value\", \"kind\": \"ellipse\", \"label\": null, \"tone\": \"accent\", \"width\": 1, \"x\": 1, \"y\": 1}").unwrap();
        let parsed: OverlayItem = serde_json::from_value(wire.clone()).unwrap();
        assert!(
            matches!(&parsed, OverlayItem::Shape(shape) if shape.kind == a13n::OverlayShapeKind::Ellipse)
        );
        assert_eq!(serde_json::to_value(parsed).unwrap(), wire);
        let standalone: a13n::OverlayShape = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(serde_json::to_value(standalone).unwrap(), wire);
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("kind");
        assert!(serde_json::from_value::<OverlayItem>(absent.clone()).is_err());
        assert!(serde_json::from_value::<a13n::OverlayShape>(absent).is_err());
        let mut unknown = wire.clone();
        unknown["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(serde_json::from_value::<OverlayItem>(unknown).is_err());
        let mut wrong = wire;
        wrong["kind"] = serde_json::json!("point");
        assert!(serde_json::from_value::<a13n::OverlayShape>(wrong).is_err());
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"id\": \"value\", \"kind\": \"label\", \"label\": null, \"text\": \"value\", \"tone\": \"accent\", \"x\": 1, \"y\": 1}").unwrap();
        let parsed: OverlayItem = serde_json::from_value(wire.clone()).unwrap();
        assert!(matches!(&parsed, OverlayItem::Label(_)));
        assert_eq!(serde_json::to_value(parsed).unwrap(), wire);
        let standalone: a13n::OverlayLabel = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(serde_json::to_value(standalone).unwrap(), wire);
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("kind");
        assert!(serde_json::from_value::<OverlayItem>(absent.clone()).is_err());
        assert!(serde_json::from_value::<a13n::OverlayLabel>(absent).is_err());
        let mut unknown = wire.clone();
        unknown["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(serde_json::from_value::<OverlayItem>(unknown).is_err());
        let mut wrong = wire;
        wrong["kind"] = serde_json::json!("point");
        assert!(serde_json::from_value::<a13n::OverlayLabel>(wrong).is_err());
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"id\": \"value\", \"kind\": \"point\", \"label\": null, \"tone\": \"accent\", \"x\": 1, \"y\": 1}").unwrap();
        let parsed: OverlayItem = serde_json::from_value(wire.clone()).unwrap();
        assert!(matches!(&parsed, OverlayItem::Point(_)));
        assert_eq!(serde_json::to_value(parsed).unwrap(), wire);
        let standalone: a13n::OverlayPoint = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(serde_json::to_value(standalone).unwrap(), wire);
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("kind");
        assert!(serde_json::from_value::<OverlayItem>(absent.clone()).is_err());
        assert!(serde_json::from_value::<a13n::OverlayPoint>(absent).is_err());
        let mut unknown = wire.clone();
        unknown["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(serde_json::from_value::<OverlayItem>(unknown).is_err());
        let mut wrong = wire;
        wrong["kind"] = serde_json::json!("label");
        assert!(serde_json::from_value::<a13n::OverlayPoint>(wrong).is_err());
    }
}
#[test]
fn wire_102() {
    const SITE: &str = "session-stream.schema.json $defs AgentOverride properties lazy_environment";
    {
        let wire: serde_json::Value = serde_json::from_str("\"on_demand\"").unwrap();
        let parsed: models::LazyEnvironment1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::LazyEnvironment1::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("true").unwrap();
        let parsed: models::LazyEnvironment1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::LazyEnvironment1::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_103() {
    const SITE: &str =
        "session-stream.schema.json $defs AgentOverride properties skill_sync anyOf 0";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"shared\"}").unwrap();
        let parsed: models::AgentOverrideSkillSync = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::AgentOverrideSkillSync::Shared(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::AgentOverrideSkillSync>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::AgentOverrideSkillSync>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"isolated\"}").unwrap();
        let parsed: models::AgentOverrideSkillSync = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::AgentOverrideSkillSync::Isolated(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::AgentOverrideSkillSync>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::AgentOverrideSkillSync>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_104() {
    const SITE: &str = "session-stream.schema.json $defs AgentOverride properties tool_search";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"automatic\": null}").unwrap();
        let parsed: models::AgentToolSearchSelection = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::AgentToolSearchSelection::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"mode\": \"native\", \"sources\": {}}").unwrap();
        let parsed: models::AgentToolSearchSelection = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::AgentToolSearchSelection::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_105() {
    const SITE: &str = "session-stream.schema.json $defs ApprovalDecision";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"action\": \"approve\"}").unwrap();
        let parsed: models::ApprovalDecision = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ApprovalDecision::Approve(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["action"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::ApprovalDecision>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("action");
        assert!(
            serde_json::from_value::<models::ApprovalDecision>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"action\": \"deny\"}").unwrap();
        let parsed: models::ApprovalDecision = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ApprovalDecision::Deny(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["action"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::ApprovalDecision>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("action");
        assert!(
            serde_json::from_value::<models::ApprovalDecision>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_106() {
    const SITE: &str = "session-stream.schema.json $defs CallResult";
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"status\": \"returned\", \"value\": {}}").unwrap();
        let parsed: models::CallResult = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::CallResult::Returned(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["status"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::CallResult>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("value");
        assert!(
            serde_json::from_value::<models::CallResult>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("status");
        assert!(
            serde_json::from_value::<models::CallResult>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"message\": \"value\", \"status\": \"failed\"}").unwrap();
        let parsed: models::CallResult = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::CallResult::Failed(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["status"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::CallResult>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("message");
        assert!(
            serde_json::from_value::<models::CallResult>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("status");
        assert!(
            serde_json::from_value::<models::CallResult>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_107() {
    const SITE: &str =
        "session-stream.schema.json $defs ConnectionSelection properties tool_prefix";
    {
        let wire: serde_json::Value = serde_json::from_str("\"value\"").unwrap();
        let parsed: models::ToolPrefix = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ToolPrefix::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("true").unwrap();
        let parsed: models::ToolPrefix = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ToolPrefix::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_108() {
    const SITE: &str =
        "session-stream.schema.json $defs DynamicSubagents properties default_thinking";
    {
        let wire: serde_json::Value = serde_json::from_str("\"value\"").unwrap();
        let parsed: models::DefaultThinking = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::DefaultThinking::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("true").unwrap();
        let parsed: models::DefaultThinking = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::DefaultThinking::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_109() {
    const SITE: &str = "session-stream.schema.json $defs EgressDestinations";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"public\"}").unwrap();
        let parsed: models::EgressDestinations = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::EgressDestinations::Public(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::EgressDestinations>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::EgressDestinations>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"allowlist\"}").unwrap();
        let parsed: models::EgressDestinations = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::EgressDestinations::Allowlist(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::EgressDestinations>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::EgressDestinations>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_110() {
    const SITE: &str = "session-stream.schema.json $defs ItemChange";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"item\": {\"content\": {}, \"first_stream_id\": \"value\", \"id\": \"value\", \"kind\": \"text_message\", \"last_stream_id\": \"value\", \"ordinal\": 1, \"started_at\": \"2026-09-26T00:00:00Z\", \"state\": \"in_progress\"}, \"op\": \"create\"}").unwrap();
        let parsed: models::ItemChange = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ItemChange::Create(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["op"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::ItemChange>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("item");
        assert!(
            serde_json::from_value::<models::ItemChange>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("op");
        assert!(
            serde_json::from_value::<models::ItemChange>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"id\": \"value\", \"op\": \"update\"}").unwrap();
        let parsed: models::ItemChange = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ItemChange::Update(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["op"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::ItemChange>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("id");
        assert!(
            serde_json::from_value::<models::ItemChange>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("op");
        assert!(
            serde_json::from_value::<models::ItemChange>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_111() {
    const SITE: &str = "session-stream.schema.json $defs OutputAlternative";
    {
        let wire: serde_json::Value = serde_json::from_str("\"text\"").unwrap();
        let parsed: models::OutputAlternative = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::OutputAlternative::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"kind\": \"structured\", \"name\": \"value\", \"schema\": {}}")
                .unwrap();
        let parsed: models::OutputAlternative = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::OutputAlternative::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_112() {
    const SITE: &str = "session-stream.schema.json $defs OutputDefinition";
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"kind\": \"structured\", \"name\": \"value\", \"schema\": {}}")
                .unwrap();
        let parsed: models::OutputDefinition = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::OutputDefinition::Structured(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::OutputDefinition>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("name");
        assert!(
            serde_json::from_value::<models::OutputDefinition>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::OutputDefinition>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"kind\": \"client_tool\", \"mode\": \"blocking\", \"name\": \"value\", \"schema\": {}}").unwrap();
        let parsed: models::OutputDefinition = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::OutputDefinition::ClientTool(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::OutputDefinition>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("name");
        assert!(
            serde_json::from_value::<models::OutputDefinition>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::OutputDefinition>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_113() {
    const SITE: &str = "session-stream.schema.json $defs Part";
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"text\": \"value\", \"type\": \"text\"}").unwrap();
        let parsed: models::Part = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Part::Text(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["type"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Part>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("text");
        assert!(
            serde_json::from_value::<models::Part>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("type");
        assert!(
            serde_json::from_value::<models::Part>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"asset_id\": \"upl_00000000000000000000000000000000\", \"type\": \"asset\"}",
        )
        .unwrap();
        let parsed: models::Part = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Part::Asset(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["type"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Part>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("asset_id");
        assert!(
            serde_json::from_value::<models::Part>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("type");
        assert!(
            serde_json::from_value::<models::Part>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"type\": \"url\", \"url\": \"builtin.example\"}").unwrap();
        let parsed: models::Part = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Part::Url(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["type"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Part>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("url");
        assert!(
            serde_json::from_value::<models::Part>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("type");
        assert!(
            serde_json::from_value::<models::Part>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"type\": \"json\", \"value\": {}}").unwrap();
        let parsed: models::Part = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 3: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Part::Json(_)),
            "{SITE} arm 3: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["type"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::Part>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("value");
        assert!(
            serde_json::from_value::<models::Part>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("type");
        assert!(
            serde_json::from_value::<models::Part>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_114() {
    const SITE: &str = "session-stream.schema.json $defs RunEnvironment";
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"mode\": \"fresh\", \"template_id\": \"upl_00000000000000000000000000000000\"}",
        )
        .unwrap();
        let parsed: models::RunEnvironment = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::RunEnvironment::Fresh(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("template_id");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"environment_id\": \"upl_00000000000000000000000000000000\", \"mode\": \"existing\"}").unwrap();
        let parsed: models::RunEnvironment = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::RunEnvironment::Existing(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("environment_id");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"none\"}").unwrap();
        let parsed: models::RunEnvironment = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::RunEnvironment::None(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::RunEnvironment>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_115() {
    const SITE: &str = "session-stream.schema.json $defs RunView properties memory_mounts items";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"access\": \"read\", \"memory_id\": \"upl_00000000000000000000000000000000\", \"name\": \"value\"}").unwrap();
        let parsed: models::RunMemoryMount = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));

        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"access\": \"read\", \"memory_id\": \"upl_00000000000000000000000000000000\", \"name\": \"value\", \"roots\": []}").unwrap();
        let parsed: models::RunMemoryMount = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));

        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_116() {
    const SITE: &str = "session-stream.schema.json $defs RunView properties pending";
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"approvals\": [], \"calls\": []}").unwrap();
        let parsed: models::Pending1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Pending1::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"approvals\": [], \"calls\": [], \"desktop_control_id\": \"value\"}",
        )
        .unwrap();
        let parsed: models::Pending1 = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::Pending1::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_117() {
    const SITE: &str = "session-stream.schema.json $defs SandboxPolicy";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"disabled\"}").unwrap();
        let parsed: models::SandboxPolicy = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SandboxPolicy::Disabled(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SandboxPolicy>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::SandboxPolicy>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"restricted\"}").unwrap();
        let parsed: models::SandboxPolicy = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SandboxPolicy::Restricted(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SandboxPolicy>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::SandboxPolicy>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"filesystem\"}").unwrap();
        let parsed: models::SandboxPolicy = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SandboxPolicy::Filesystem(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SandboxPolicy>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::SandboxPolicy>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_118() {
    const SITE: &str = "session-stream.schema.json $defs ScheduleRule";
    {
        let wire: serde_json::Value = serde_json::from_str(
            "{\"expression\": \"value\", \"timezone\": \"value\", \"type\": \"cron\"}",
        )
        .unwrap();
        let parsed: models::ScheduleRule = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ScheduleRule::AnyOf0(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"run_at\": \"2026-09-26T00:00:00Z\", \"type\": \"once\"}")
                .unwrap();
        let parsed: models::ScheduleRule = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ScheduleRule::AnyOf1(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_119() {
    const SITE: &str = "session-stream.schema.json $defs SessionIsolation";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"mode\": \"native\"}").unwrap();
        let parsed: models::SessionIsolation = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SessionIsolation::Native(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SessionIsolation>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::SessionIsolation>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value = serde_json::from_str("{\"backend\": \"boxlite\", \"cpus\": 1, \"image\": \"value\", \"memory_mib\": 128, \"mode\": \"vm\"}").unwrap();
        let parsed: models::SessionIsolation = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SessionIsolation::Vm(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["mode"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SessionIsolation>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("backend");
        assert!(
            serde_json::from_value::<models::SessionIsolation>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("mode");
        assert!(
            serde_json::from_value::<models::SessionIsolation>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_120() {
    const SITE: &str = "session-stream.schema.json $defs SkillTrigger";
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"executable\": \"value\", \"kind\": \"shell_command\"}")
                .unwrap();
        let parsed: models::SkillTrigger = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SkillTrigger::ShellCommand(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("executable");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"kind\": \"file_path\", \"path\": \"value\"}").unwrap();
        let parsed: models::SkillTrigger = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SkillTrigger::FilePath(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("path");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"kind\": \"tool\", \"tool_id\": \"value\"}").unwrap();
        let parsed: models::SkillTrigger = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 2: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SkillTrigger::Tool(_)),
            "{SITE} arm 2: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("tool_id");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"group\": \"value\", \"kind\": \"tool_group\"}").unwrap();
        let parsed: models::SkillTrigger = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 3: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::SkillTrigger::ToolGroup(_)),
            "{SITE} arm 3: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["kind"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("group");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("kind");
        assert!(
            serde_json::from_value::<models::SkillTrigger>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
#[test]
fn wire_121() {
    const SITE: &str = "session-stream.schema.json $defs ToolPermissionSetting";
    {
        let wire: serde_json::Value = serde_json::from_str("\"allow\"").unwrap();
        let parsed: models::ToolPermissionSetting = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ToolPermissionSetting::Allow),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("\"inherit\"").unwrap();
        let parsed: models::ToolPermissionSetting = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ToolPermissionSetting::Inherit),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_122() {
    const SITE: &str = "session-stream.schema.json $defs ToolsetKey";
    {
        let wire: serde_json::Value = serde_json::from_str("\"files\"").unwrap();
        let parsed: models::ToolsetKey = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ToolsetKey::Files),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
    {
        let wire: serde_json::Value = serde_json::from_str("\"agents\"").unwrap();
        let parsed: models::ToolsetKey = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ToolsetKey::Agents),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
    }
}
#[test]
fn wire_123() {
    const SITE: &str = "thread-stream.schema.json $defs ItemChange";
    {
        let wire: serde_json::Value = serde_json::from_str("{\"item\": {\"content\": {}, \"first_stream_id\": \"value\", \"id\": \"value\", \"kind\": \"text_message\", \"last_stream_id\": \"value\", \"ordinal\": 1, \"started_at\": \"2026-09-26T00:00:00Z\", \"state\": \"in_progress\"}, \"op\": \"create\"}").unwrap();
        let parsed: models::ItemChange = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 0: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ItemChange::Create(_)),
            "{SITE} arm 0: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["op"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::ItemChange>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("item");
        assert!(
            serde_json::from_value::<models::ItemChange>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("op");
        assert!(
            serde_json::from_value::<models::ItemChange>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
    {
        let wire: serde_json::Value =
            serde_json::from_str("{\"id\": \"value\", \"op\": \"update\"}").unwrap();
        let parsed: models::ItemChange = serde_json::from_value(wire.clone())
            .unwrap_or_else(|error| panic!("{SITE} arm 1: {error}; {wire}"));
        assert!(
            matches!(&parsed, models::ItemChange::Update(_)),
            "{SITE} arm 1: {parsed:?}"
        );
        assert_retained(&wire, &serde_json::to_value(parsed).unwrap(), SITE);
        let mut invalid = wire.clone();
        invalid["op"] = serde_json::json!("no-such-wire-tag");
        assert!(
            serde_json::from_value::<models::ItemChange>(invalid).is_err(),
            "{SITE} unknown tag"
        );
        let mut absent = wire.clone();
        absent.as_object_mut().unwrap().remove("id");
        assert!(
            serde_json::from_value::<models::ItemChange>(absent).is_err(),
            "{SITE} missing branch field"
        );
        let mut missing = wire;
        missing.as_object_mut().unwrap().remove("op");
        assert!(
            serde_json::from_value::<models::ItemChange>(missing).is_err(),
            "{SITE} missing tag"
        );
    }
}
const SITES: &[&[&str]] = &[
    &[
        "openapi.json",
        "components",
        "schemas",
        "AgentConfig-Input",
        "properties",
        "lazy_environment",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "AgentConfig-Input",
        "properties",
        "skill_sync",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "AgentConfig-Input",
        "properties",
        "tool_search",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "AgentConfig-Output",
        "properties",
        "lazy_environment",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "AgentConfig-Output",
        "properties",
        "skill_sync",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "AgentConfig-Output",
        "properties",
        "tool_search",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "AgentOverride-Input",
        "properties",
        "lazy_environment",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "AgentOverride-Input",
        "properties",
        "skill_sync",
        "anyOf",
        "0",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "AgentOverride-Input",
        "properties",
        "tool_search",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "AgentOverride-Output",
        "properties",
        "lazy_environment",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "AgentOverride-Output",
        "properties",
        "skill_sync",
        "anyOf",
        "0",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "AgentOverride-Output",
        "properties",
        "tool_search",
    ],
    &["openapi.json", "components", "schemas", "ApprovalDecision"],
    &[
        "openapi.json",
        "components",
        "schemas",
        "AuthenticationCase",
        "properties",
        "equals",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "BrowserBindingInput-Input",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "BudgetCreate",
        "properties",
        "limit_amount",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "BudgetUpdate",
        "properties",
        "limit_amount",
    ],
    &["openapi.json", "components", "schemas", "CallResult"],
    &[
        "openapi.json",
        "components",
        "schemas",
        "CollectorStatus",
        "properties",
        "state",
    ],
    &["openapi.json", "components", "schemas", "ConnectionConfig"],
    &[
        "openapi.json",
        "components",
        "schemas",
        "ConnectionSelection",
        "properties",
        "tool_prefix",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "ConnectorConfig",
        "properties",
        "tool_prefix",
    ],
    &["openapi.json", "components", "schemas", "CpuLimit"],
    &[
        "openapi.json",
        "components",
        "schemas",
        "DiscoverySource",
        "properties",
        "default_tool_prefix",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "DynamicSubagents-Input",
        "properties",
        "default_thinking",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "DynamicSubagents-Output",
        "properties",
        "default_thinking",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "EgressDestinations",
    ],
    &["openapi.json", "components", "schemas", "EnteredCredential"],
    &[
        "openapi.json",
        "components",
        "schemas",
        "EnvironmentQuery",
        "properties",
        "metric",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "ExternalSecretRef",
        "properties",
        "version",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "GeometryChange",
        "properties",
        "size",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "IceServer",
        "properties",
        "urls",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "ItemPage",
        "properties",
        "items",
        "items",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "McpConfig",
        "properties",
        "tool_prefix",
    ],
    &["openapi.json", "components", "schemas", "MemoryLimit"],
    &[
        "openapi.json",
        "components",
        "schemas",
        "ModelCatalogPage",
        "properties",
        "items",
        "items",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "OrganizationPolicy",
        "properties",
        "trigger",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "OrganizationTarget",
    ],
    &["openapi.json", "components", "schemas", "OutputAlternative"],
    &["openapi.json", "components", "schemas", "OutputDefinition"],
    &["openapi.json", "components", "schemas", "PanelQuery"],
    &["openapi.json", "components", "schemas", "Part"],
    &[
        "openapi.json",
        "components",
        "schemas",
        "PriceComponent-Input",
        "properties",
        "price",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "PriceTier-Input",
        "properties",
        "price",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "RecipeOverrides",
        "properties",
        "volumes",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "RunEnvironment-Input",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "RunEnvironment-Output",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "RunView",
        "properties",
        "memory_mounts",
        "items",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "RunView",
        "properties",
        "pending",
    ],
    &["openapi.json", "components", "schemas", "SandboxPolicy"],
    &["openapi.json", "components", "schemas", "SavedTarget"],
    &["openapi.json", "components", "schemas", "ScheduleRule"],
    &["openapi.json", "components", "schemas", "SessionIsolation"],
    &[
        "openapi.json",
        "components",
        "schemas",
        "SkillCreate",
        "properties",
        "source",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "SkillManifest",
        "properties",
        "source",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "SkillRevisionCreate",
        "properties",
        "source",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "SkillRevisionSummary",
        "properties",
        "source",
    ],
    &["openapi.json", "components", "schemas", "SkillTrigger"],
    &[
        "openapi.json",
        "components",
        "schemas",
        "SkillValidate",
        "properties",
        "source",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "SpanReadPage",
        "properties",
        "items",
        "items",
    ],
    &["openapi.json", "components", "schemas", "Target"],
    &[
        "openapi.json",
        "components",
        "schemas",
        "ThemeView",
        "properties",
        "description",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "ThemeView",
        "properties",
        "label",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "ToolPermissionSetting",
    ],
    &["openapi.json", "components", "schemas", "ToolsetKey"],
    &[
        "openapi.json",
        "components",
        "schemas",
        "TypedQuery",
        "properties",
        "metric",
    ],
    &[
        "openapi.json",
        "components",
        "schemas",
        "UsageLimits-Input",
        "properties",
        "cost_limit",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/agents/{agent_id}/revisions",
        "get",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/agents/{agent_id}/revisions/{revision_id}",
        "get",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/connections/{connection_id}/tools/definitions",
        "get",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/connector-providers/{provider_id}/apps/{app}/actions/definitions",
        "get",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/devices/{device_id}/metrics/query",
        "post",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/environments",
        "post",
        "requestBody",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/environments/{environment_id}/files",
        "post",
        "requestBody",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/environments/{environment_id}/files",
        "post",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/environments/{environment_id}/metrics/query",
        "post",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/metrics-data-sources/{source_id}/query",
        "post",
        "requestBody",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/model-catalog",
        "get",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/runs/{run_id}",
        "get",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/runs/{run_id}/agent",
        "get",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/runs/{run_id}/attempts/{attempt_id}/trace",
        "get",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/runs/{run_id}/contents/{content_id}",
        "get",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/runs/{run_id}/items",
        "get",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/sessions",
        "get",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/threads",
        "get",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/threads/{thread_id}/environments/{mount_name}/files",
        "post",
        "requestBody",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/threads/{thread_id}/environments/{mount_name}/files",
        "post",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/threads/{thread_id}/inbox",
        "get",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/threads/{thread_id}/inbox/{entry_id}",
        "get",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/threads/{thread_id}/tool-executions/{execution_id}/respond",
        "post",
        "requestBody",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/toolsets/definitions",
        "get",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/traces",
        "get",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/traces/search",
        "get",
        "parameters",
        "11",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/traces/search",
        "get",
        "parameters",
        "12",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/traces/search",
        "get",
        "parameters",
        "13",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/traces/search",
        "get",
        "parameters",
        "14",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/traces/{trace_id}",
        "get",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "openapi.json",
        "paths",
        "/api/v1/traces/{trace_id}/spans",
        "get",
        "responses",
        "200",
        "content",
        "application/json",
        "schema",
    ],
    &[
        "realtime-stream.schema.json",
        "$defs",
        "DesktopOverlaySnapshot",
        "properties",
        "items",
        "items",
    ],
    &["realtime-stream.schema.json", "$defs", "LimitReason"],
    &["realtime-stream.schema.json", "$defs", "MessageInput"],
    &[
        "session-stream.schema.json",
        "$defs",
        "AgentOverride",
        "properties",
        "lazy_environment",
    ],
    &[
        "session-stream.schema.json",
        "$defs",
        "AgentOverride",
        "properties",
        "skill_sync",
        "anyOf",
        "0",
    ],
    &[
        "session-stream.schema.json",
        "$defs",
        "AgentOverride",
        "properties",
        "tool_search",
    ],
    &["session-stream.schema.json", "$defs", "ApprovalDecision"],
    &["session-stream.schema.json", "$defs", "CallResult"],
    &[
        "session-stream.schema.json",
        "$defs",
        "ConnectionSelection",
        "properties",
        "tool_prefix",
    ],
    &[
        "session-stream.schema.json",
        "$defs",
        "DynamicSubagents",
        "properties",
        "default_thinking",
    ],
    &["session-stream.schema.json", "$defs", "EgressDestinations"],
    &["session-stream.schema.json", "$defs", "ItemChange"],
    &["session-stream.schema.json", "$defs", "OutputAlternative"],
    &["session-stream.schema.json", "$defs", "OutputDefinition"],
    &["session-stream.schema.json", "$defs", "Part"],
    &["session-stream.schema.json", "$defs", "RunEnvironment"],
    &[
        "session-stream.schema.json",
        "$defs",
        "RunView",
        "properties",
        "memory_mounts",
        "items",
    ],
    &[
        "session-stream.schema.json",
        "$defs",
        "RunView",
        "properties",
        "pending",
    ],
    &["session-stream.schema.json", "$defs", "SandboxPolicy"],
    &["session-stream.schema.json", "$defs", "ScheduleRule"],
    &["session-stream.schema.json", "$defs", "SessionIsolation"],
    &["session-stream.schema.json", "$defs", "SkillTrigger"],
    &[
        "session-stream.schema.json",
        "$defs",
        "ToolPermissionSetting",
    ],
    &["session-stream.schema.json", "$defs", "ToolsetKey"],
    &["thread-stream.schema.json", "$defs", "ItemChange"],
];

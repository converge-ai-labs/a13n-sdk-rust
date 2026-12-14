use crate::common;
use a13n::{
    Error, ProtocolKind, apply_item_patch,
    models::{Item, ItemPatch, ItemState},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;

#[derive(Deserialize)]
struct Scenario {
    full_content: bool,
    steps: Vec<Step>,
    items: Vec<Item>,
}

#[derive(Deserialize)]
struct Step {
    patch: Option<ItemPatch>,
}

#[test]
fn upstream_snapshot_cuts_and_patch_suffixes_match() {
    let scenarios: Vec<Scenario> =
        serde_json::from_str(include_str!("../fixtures/item-patches.json")).unwrap();
    assert_eq!(scenarios.len(), 2);
    for scenario in scenarios {
        let expected: HashMap<_, _> = scenario
            .items
            .into_iter()
            .map(|item| (item.id.clone(), item))
            .collect();
        let mut baseline = HashMap::new();
        for cut in 0..=scenario.steps.len() {
            let mut items = baseline.clone();
            for patch in scenario.steps[cut..]
                .iter()
                .filter_map(|step| step.patch.as_ref())
            {
                apply_item_patch(&mut items, patch).unwrap();
            }
            assert_eq!(
                items, expected,
                "full_content={}, cut={cut}",
                scenario.full_content
            );
            if let Some(patch) = scenario.steps.get(cut).and_then(|step| step.patch.as_ref()) {
                apply_item_patch(&mut baseline, patch).unwrap();
            }
        }
    }
}

fn patch(value: Value) -> ItemPatch {
    serde_json::from_value(json!({"changes":value})).unwrap()
}

#[test]
fn ordered_changes_keep_referenced_previews_and_only_commit_on_success() {
    let reference =
        json!({"id":"saved","media_type":"text/plain","preview":"prefix…","size_bytes":100});
    let mut item = common::sample("Item");
    item["id"] = json!("item");
    item["ended_at"] = json!("2023-11-14T22:13:20Z");
    item["content"] =
        json!({"text":"prefix…","obsolete":"preview","nested":{"text":"zero","other":42}});
    item["content_refs"] = json!({"text":reference,"obsolete":reference});
    let mut items = HashMap::new();
    let create = json!({"op":"create","item":item});
    apply_item_patch(&mut items, &patch(json!([
        create,
        {"op":"update","id":"item","append":[{"path":["text"],"text":" must not appear"},{"path":["nested","text"],"text":" one"}]}
    ]))).unwrap();
    assert_eq!(items["item"].content["text"], "prefix…");
    assert!(
        items["item"]
            .content_refs
            .as_ref()
            .unwrap()
            .contains_key("text")
    );
    assert_eq!(
        items["item"].content["nested"],
        json!({"text":"zero one","other":42})
    );
    assert!(items["item"].ended_at.unwrap().is_some());

    let update = json!({"op":"update","id":"item","set":{"text":"two","nested":{"text":"reset"}},
        "unset":["obsolete"],"append":[{"path":["text"],"text":" three"}],
        "fields":{"ended_at":null,"state":"waiting","last_stream_id":"1-9"}});
    let typed = patch(json!([update]));
    assert_eq!(
        serde_json::to_value(&typed).unwrap(),
        json!({"changes":[update]})
    );
    apply_item_patch(&mut items, &typed).unwrap();
    assert_eq!(items["item"].state, ItemState::Waiting);
    assert_eq!(items["item"].last_stream_id, "1-9");
    assert_eq!(items["item"].ended_at, Some(None));
    assert_eq!(items["item"].content["text"], "two three");
    assert_eq!(items["item"].content["nested"], json!({"text":"reset"}));
    assert!(!items["item"].content.contains_key("obsolete"));
    assert!(items["item"].content_refs.is_none());

    let baseline = items.clone();
    for bad_change in [
        json!({"op":"update","id":"missing"}),
        json!({"op":"update","id":"item","append":[{"path":["nested","missing"],"text":"no base"}]}),
        json!({"op":"update","id":"item","append":[{"path":["nested"],"text":"not a string"}]}),
    ] {
        let bad_patch = patch(json!([
            {"op":"update","id":"item","set":{"text":"must not persist"}}, bad_change
        ]));
        assert!(
            matches!(apply_item_patch(&mut items, &bad_patch), Err(Error::UnexpectedResponse(error)) if error.kind == ProtocolKind::InvalidItemPatch)
        );
        assert_eq!(items, baseline);
    }
}

#[test]
fn patch_wire_requires_discriminators_and_nonempty_changes_and_paths() {
    for invalid in [
        json!({"id":"i","kind":"observation","state":"completed"}),
        json!({"changes":[]}),
        json!({"changes":[{"id":"i"}]}),
        json!({"changes":[{"op":"future","id":"i"}]}),
        json!({"changes":[{"op":"update","id":"i","append":[{"path":[],"text":"x"}]}]}),
    ] {
        assert!(serde_json::from_value::<ItemPatch>(invalid).is_err());
    }
}

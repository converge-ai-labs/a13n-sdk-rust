use a13n::models;
use serde_json::Value;
use std::collections::BTreeSet;

fn assert_retained(input: &Value, output: &Value, site: &str) {
    match input {
        Value::Object(fields) => {
            assert!(output.is_object(), "{site}");
            for (key, value) in fields {
                let encoded = output
                    .get(key)
                    .unwrap_or_else(|| panic!("{site}: lost {key}: {input}"));
                assert_retained(value, encoded, site);
            }
        }
        Value::Array(items) => {
            let encoded = output.as_array().expect("wire array");
            assert_eq!(items.len(), encoded.len(), "{site}");
            for (value, encoded) in items.iter().zip(encoded) {
                assert_retained(value, encoded, site);
            }
        }
        Value::Number(_) if output.is_number() => {
            assert_eq!(input.as_f64(), output.as_f64(), "{site}")
        }
        _ => assert_eq!(input, output, "{site}"),
    }
}

include!("../../src/generated/wire_tests.rs");

#[test]
fn generated_inventory_covers_all_raw_union_sites() {
    fn visit(value: &Value, path: &mut Vec<String>, sites: &mut BTreeSet<Vec<String>>) {
        if let Value::Object(fields) = value {
            let tagged = fields.contains_key("oneOf") && fields.contains_key("discriminator");
            let untagged = value["anyOf"]
                .as_array()
                .is_some_and(|arms| arms.iter().filter(|arm| arm["type"] != "null").count() > 1);
            if tagged || untagged {
                assert!(sites.insert(path.clone()));
            }
            for (key, child) in fields {
                path.push(key.clone());
                visit(child, path, sites);
                path.pop();
            }
        } else if let Value::Array(items) = value {
            for (index, child) in items.iter().enumerate() {
                path.push(index.to_string());
                visit(child, path, sites);
                path.pop();
            }
        }
    }
    let mut expected = BTreeSet::new();
    for (name, input) in [
        ("openapi.json", include_str!("../../contract/openapi.json")),
        (
            "session-stream.schema.json",
            include_str!("../../contract/session-stream.schema.json"),
        ),
        (
            "thread-stream.schema.json",
            include_str!("../../contract/thread-stream.schema.json"),
        ),
        (
            "realtime-stream.schema.json",
            include_str!("../../contract/realtime-stream.schema.json"),
        ),
    ] {
        visit(
            &serde_json::from_str(input).unwrap(),
            &mut vec![name.to_owned()],
            &mut expected,
        );
    }
    let actual: BTreeSet<Vec<String>> = SITES
        .iter()
        .map(|site| site.iter().map(|key| (*key).to_owned()).collect())
        .collect();
    assert_eq!(actual, expected);
}

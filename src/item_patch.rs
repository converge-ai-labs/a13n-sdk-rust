use crate::{
    Error, ProtocolError, ProtocolKind,
    models::{Item, ItemChange, ItemPatch},
};
use serde_json::Value;
use std::collections::HashMap;

/// Apply one event's ordered display changes to the caller's snapshot.
///
/// A missing baseline or text base leaves the snapshot unchanged. Refresh from
/// the Service before applying more patches after a gap. Content references
/// remain authoritative until a patch replaces or unsets the referenced field.
pub fn apply_item_patch(items: &mut HashMap<String, Item>, patch: &ItemPatch) -> Result<(), Error> {
    let invalid = || ProtocolError::local(ProtocolKind::InvalidItemPatch);
    if patch.changes.is_empty() {
        return Err(invalid());
    }
    let mut changed = HashMap::new();
    for change in &patch.changes {
        match change {
            ItemChange::Create(create) => {
                changed.insert(create.item.id.clone(), (*create.item).clone());
            }
            ItemChange::Update(update) => {
                if !changed.contains_key(&update.id) {
                    changed.insert(
                        update.id.clone(),
                        items.get(&update.id).ok_or_else(invalid)?.clone(),
                    );
                }
                let item = changed.get_mut(&update.id).expect("inserted above");
                if let Some(set) = &update.set {
                    item.content.extend(set.clone());
                    if let Some(refs) = &mut item.content_refs {
                        for key in set.keys() {
                            refs.remove(key);
                        }
                    }
                }
                if let Some(unset) = &update.unset {
                    for key in unset {
                        item.content.remove(key);
                        if let Some(refs) = &mut item.content_refs {
                            refs.remove(key);
                        }
                    }
                }
                for append in update.append.iter().flatten() {
                    let (key, nested) = append.path.split_first().ok_or_else(invalid)?;
                    if item
                        .content_refs
                        .as_ref()
                        .is_some_and(|refs| refs.contains_key(key))
                    {
                        continue;
                    }
                    let mut value = item.content.get_mut(key).ok_or_else(invalid)?;
                    for key in nested {
                        value = value
                            .as_object_mut()
                            .and_then(|obj| obj.get_mut(key))
                            .ok_or_else(invalid)?;
                    }
                    let Value::String(text) = value else {
                        return Err(invalid());
                    };
                    text.push_str(&append.text);
                }
                if item.content_refs.as_ref().is_some_and(HashMap::is_empty) {
                    item.content_refs = None;
                }
                if let Some(fields) = &update.fields {
                    if let Some(ended_at) = fields.ended_at {
                        item.ended_at = Some(ended_at);
                    }
                    if let Some(kind) = &fields.kind {
                        item.kind = kind.clone();
                    }
                    if let Some(id) = &fields.last_stream_id {
                        item.last_stream_id.clone_from(id);
                    }
                    if let Some(state) = &fields.state {
                        item.state = state.clone();
                    }
                }
            }
        }
    }
    items.extend(changed);
    Ok(())
}

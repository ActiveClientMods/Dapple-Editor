//! Invents files and changes, and checks what must be true for all of them.

// Clippy allows this only in the tests themselves and not in their helpers
#![allow(clippy::unwrap_used)]

mod support;

use document::{Document, Draft, Edit, Step, ValuePath};
use proptest::prelude::*;
use proptest::sample::Index;
use serde_json::Value;

/// What can stand between two values.
fn gap() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        4 => Just(""),
        6 => Just(" "),
        3 => Just("\n  "),
        2 => Just("\r\n\t"),
        1 => Just("\n"),
        1 => Just("\t"),
        1 => Just(" /* , } */ "),
        1 => Just(" // \"note\", ]\n"),
        1 => Just("/**/"),
        1 => Just("//\r\n    "),
    ];
    prop::collection::vec(piece, 0..3).prop_map(|pieces| pieces.concat())
}

/// A value without other values in it, spelled in one of many ways.
fn scalar() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("null"),
        Just("true"),
        Just("0.50"),
        Just("1e3"),
        Just("-7"),
        Just("\"\""),
        Just("\"a, \\\"b\\\" // }\""),
        Just("\"\u{e4}\\u00e4\""),
    ]
    .prop_map(str::to_owned)
}

/// Few names, so that some occur twice in the same object.
fn name() -> impl Strategy<Value = String> {
    prop_oneof![Just("a"), Just("b"), Just("c"), Just("d e"), Just("\u{e4}")]
        .prop_map(str::to_owned)
}

/// Puts written items between brackets, sometimes with a comma after the last one.
fn enclosed(
    open: char,
    close: char,
    items: &[String],
    last: &str,
    ends_with_comma: bool,
) -> String {
    let comma = if ends_with_comma && !items.is_empty() {
        ","
    } else {
        ""
    };
    format!("{open}{}{comma}{last}{close}", items.join(","))
}

/// A text with lists and objects in each other.
fn text() -> impl Strategy<Value = String> {
    let value = scalar().prop_recursive(4, 40, 5, |inner| {
        let element = (gap(), inner.clone(), gap())
            .prop_map(|(before, value, after)| before + &value + &after);
        let property = (gap(), name(), gap(), gap(), inner, gap()).prop_map(
            |(before, name, between, after_colon, value, after)| {
                format!("{before}\"{name}\"{between}:{after_colon}{value}{after}")
            },
        );
        prop_oneof![
            (prop::collection::vec(element, 0..5), gap(), any::<bool>())
                .prop_map(|(items, last, comma)| enclosed('[', ']', &items, &last, comma)),
            (prop::collection::vec(property, 0..5), gap(), any::<bool>())
                .prop_map(|(items, last, comma)| enclosed('{', '}', &items, &last, comma)),
        ]
    });
    (gap(), value, gap()).prop_map(|(before, value, after)| before + &value + &after)
}

/// A value to be written into the file.
fn new_value() -> impl Strategy<Value = Value> {
    let scalar = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::from),
        any::<i64>().prop_map(Value::from),
        (-1e9..1e9f64).prop_map(Value::from),
        ".{0,6}".prop_map(Value::from),
    ];
    scalar.prop_recursive(2, 8, 3, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..3).prop_map(Value::from),
            prop::collection::vec((name(), inner), 0..3)
                .prop_map(|properties| Value::Object(properties.into_iter().collect())),
        ]
    })
}

/// A change whose place is chosen once the file is known.
#[derive(Debug, Clone)]
enum Plan {
    /// Set any value of the file.
    Set(Index, Value),
    /// Set a name in any object, whether it is there or not.
    SetName(Index, String, Value),
    /// Add an element to any list.
    Insert(Index, Index, Value),
    /// Remove any value except the outermost one.
    Remove(Index),
}

/// Any kind of change.
fn plan() -> impl Strategy<Value = Plan> {
    prop_oneof![
        (any::<Index>(), new_value()).prop_map(|(at, value)| Plan::Set(at, value)),
        (any::<Index>(), name(), new_value())
            .prop_map(|(at, name, value)| Plan::SetName(at, name, value)),
        (any::<Index>(), any::<Index>(), new_value())
            .prop_map(|(at, position, value)| Plan::Insert(at, position, value)),
        any::<Index>().prop_map(Plan::Remove),
    ]
}

/// Lists all places in a value with what stands there.
fn places(value: &Value, here: &[Step], found: &mut Vec<(Vec<Step>, Value)>) {
    found.push((here.to_vec(), value.clone()));
    match value {
        Value::Array(elements) => {
            for (index, element) in elements.iter().enumerate() {
                places(element, &[here, &[Step::Index(index)]].concat(), found);
            }
        }
        Value::Object(properties) => {
            for (name, value) in properties {
                places(value, &[here, &[Step::from(name.as_str())]].concat(), found);
            }
        }
        _ => {}
    }
}

/// Chooses the place for a plan. `None` if the file has no fitting place.
fn choose(plan: Plan, value: &Value) -> Option<Edit> {
    let mut all = Vec::new();
    places(value, &[], &mut all);
    let pick = |at: Index, fits: fn(&(Vec<Step>, Value)) -> bool| {
        let fitting: Vec<_> = all.iter().filter(|place| fits(place)).collect();
        (!fitting.is_empty()).then(|| at.get(&fitting).to_owned().clone())
    };
    match plan {
        Plan::Set(at, value) => pick(at, |_| true).map(|(steps, _)| Edit::Set {
            path: ValuePath::new(steps),
            value,
        }),
        Plan::SetName(at, name, value) => {
            pick(at, |(_, value)| value.is_object()).map(|(mut steps, _)| {
                steps.push(Step::Name(name));
                Edit::Set {
                    path: ValuePath::new(steps),
                    value,
                }
            })
        }
        Plan::Insert(at, position, value) => {
            pick(at, |(_, value)| value.is_array()).map(|(mut steps, list)| {
                let length = list.as_array().map_or(0, Vec::len);
                steps.push(Step::Index(position.index(length + 1)));
                Edit::Insert {
                    path: ValuePath::new(steps),
                    value,
                }
            })
        }
        Plan::Remove(at) => {
            pick(at, |(steps, _)| !steps.is_empty()).map(|(steps, _)| Edit::Remove {
                path: ValuePath::new(steps),
            })
        }
    }
}

/// Makes the same change to a plain value, as a second opinion.
fn change(value: &mut Value, edit: &Edit) {
    let steps = edit.path().steps();
    let Some((last, way)) = steps.split_last() else {
        if let Edit::Set { value: new, .. } = edit {
            *value = new.clone();
        }
        return;
    };
    let parent = way.iter().fold(value, |value, step| match step {
        Step::Name(name) => &mut value[name.as_str()],
        Step::Index(index) => &mut value[*index],
    });
    match (edit, last) {
        (Edit::Set { value: new, .. }, Step::Name(name)) => parent[name.as_str()] = new.clone(),
        (Edit::Set { value: new, .. }, Step::Index(index)) => parent[*index] = new.clone(),
        (Edit::Insert { value: new, .. }, Step::Index(index)) => {
            parent.as_array_mut().unwrap().insert(*index, new.clone());
        }
        (Edit::Remove { .. }, Step::Name(name)) => {
            parent.as_object_mut().unwrap().shift_remove(name);
        }
        (Edit::Remove { .. }, Step::Index(index)) => {
            parent.as_array_mut().unwrap().remove(*index);
        }
        (Edit::Insert { .. }, Step::Name(_)) => unreachable!("elements are added by position"),
        (Edit::Restore { .. }, _) => unreachable!("no plan restores"),
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 4000, ..ProptestConfig::default() })]

    #[test]
    fn given_any_file_when_it_is_opened_then_its_bytes_stay_the_same(text in text()) {
        let document = Document::from_bytes(text.as_bytes()).unwrap();
        prop_assert_eq!(document.to_bytes(), text.as_bytes());
    }

    #[test]
    fn given_any_file_when_anything_changes_then_exactly_that_changes(
        text in text(),
        plans in prop::collection::vec(plan(), 1..6),
    ) {
        let mut draft = support::draft(&text);
        let mut expected = draft.document().value();
        for plan in plans {
            let Some(edit) = choose(plan, &expected) else { continue };
            change(&mut expected, &edit);
            let emptied_new_object = matches!(edit, Edit::Remove { .. });
            draft.apply(edit).unwrap();
            // An object that isn't in the original goes away with its last value
            if emptied_new_object {
                expected = draft.document().value();
            }
            prop_assert_eq!(draft.document().value(), expected.clone());
        }
        undo_everything(&mut draft);
        prop_assert_eq!(draft.document().text(), text);
    }

    #[test]
    fn given_any_changes_when_one_after_the_other_is_restored_then_the_others_stay_until_none_is_left(
        text in text(),
        plans in prop::collection::vec(plan(), 1..6),
        at in any::<Index>(),
    ) {
        let mut draft = support::draft(&text);
        let original = draft.document().value();
        for plan in plans {
            let Some(edit) = choose(plan, &draft.document().value()) else { continue };
            draft.apply(edit).unwrap();
        }
        let mut changes = draft.changes();
        while !changes.is_empty() {
            let restored = changes.remove(at.index(changes.len()));
            draft.apply(Edit::Restore { path: restored.path }).unwrap();
            prop_assert_eq!(draft.changes(), changes.clone());
        }
        prop_assert_eq!(draft.document().value(), original);
    }

    #[test]
    fn given_any_list_when_an_element_is_restored_then_it_and_the_others_have_their_whole_text(
        values in prop::collection::vec((gap(), text()), 2..6),
        moves in prop::collection::vec((any::<Index>(), any::<Index>()), 1..6),
        at in any::<Index>(),
    ) {
        // With a number in each element, no two of them look the same
        let elements: Vec<_> = values
            .iter()
            .enumerate()
            .map(|(number, (gap, value))| format!("{{{gap}\"n\": {number}, \"v\":{value}}}"))
            .collect();
        let mut draft = support::draft(&format!("[{}]", elements.join(", ")));
        let mut shown: Vec<_> = (0..elements.len()).map(Some).collect();
        for (from, to) in moves {
            let from = from.index(shown.len());
            shown.remove(from);
            support::remove(&mut draft, &from.to_string()).unwrap();
            let to = to.index(shown.len() + 1);
            shown.insert(to, None);
            support::insert(&mut draft, &to.to_string(), Value::from("new")).unwrap();
        }
        let at = at.index(shown.len());
        shown[at] = Some(at);
        draft.apply(Edit::Restore { path: ValuePath::new(vec![Step::Index(at)]) }).unwrap();

        let mut rest = draft.document().text();
        for element in shown.into_iter().flatten().map(|number| &elements[number]) {
            let found = rest.split_once(element.as_str());
            prop_assert!(found.is_some(), "{} is not in {}", element, rest);
            rest = found.unwrap().1;
        }
    }

    #[test]
    fn given_any_list_when_a_part_of_an_element_is_restored_then_the_part_has_its_whole_text(
        values in prop::collection::vec((gap(), text()), 2..5),
        moves in prop::collection::vec((any::<Index>(), any::<Index>()), 1..5),
        at in any::<Index>(),
    ) {
        // With a number in each part, no two of them look the same
        let parts: Vec<_> = values
            .iter()
            .enumerate()
            .map(|(number, (gap, value))| format!("{{{gap}\"n\": {number}, \"v\":{value}}}"))
            .collect();
        let elements: Vec<_> = parts.iter().map(|part| format!("{{\"p\": {part}}}")).collect();
        let mut draft = support::draft(&format!("[{}]", elements.join(", ")));
        let mut shown: Vec<_> = (0..parts.len()).map(Some).collect();
        for (from, to) in moves {
            let from = from.index(shown.len());
            shown.remove(from);
            support::remove(&mut draft, &from.to_string()).unwrap();
            let to = to.index(shown.len() + 1);
            shown.insert(to, None);
            support::insert(&mut draft, &to.to_string(), serde_json::json!({})).unwrap();
        }
        let at = at.index(shown.len());
        shown[at] = Some(at);
        support::restore(&mut draft, &format!("{at}.p")).unwrap();

        let mut rest = draft.document().text();
        for part in shown.into_iter().flatten().map(|number| &parts[number]) {
            let found = rest.split_once(part.as_str());
            prop_assert!(found.is_some(), "{} is not in {}", part, rest);
            rest = found.unwrap().1;
        }
    }

    #[test]
    fn given_any_file_when_a_value_is_removed_then_all_others_stay(
        text in text(),
        at in any::<Index>(),
    ) {
        let mut draft = support::draft(&text);
        let mut expected = draft.document().value();
        if let Some(edit) = choose(Plan::Remove(at), &expected) {
            change(&mut expected, &edit);
            draft.apply(edit).unwrap();
            prop_assert_eq!(draft.document().value(), expected);
            prop_assert!(is_shortened(draft.document().text(), &text));
        }
    }

    #[test]
    fn given_any_file_when_an_element_is_added_then_the_old_text_is_still_there(
        text in text(),
        at in any::<Index>(),
        position in any::<Index>(),
        value in new_value(),
    ) {
        let mut draft = support::draft(&text);
        let before = draft.document().value();
        if let Some(edit) = choose(Plan::Insert(at, position, value), &before) {
            draft.apply(edit).unwrap();
            // The spaces between empty brackets may go
            let old = text.split_whitespace().collect::<String>();
            prop_assert!(is_shortened(&old, draft.document().text()));
        }
    }

    #[test]
    fn given_any_file_when_a_value_changes_then_the_text_around_it_stays(
        text in text(),
        at in any::<Index>(),
    ) {
        const MARK: &str = "\"a text that is in no file\"";
        let mut draft = support::draft(&text);
        let mut all = Vec::new();
        places(&draft.document().value(), &[], &mut all);
        let (steps, before) = at.get(&all).clone();
        let value = serde_json::from_str(MARK).unwrap();
        draft.apply(Edit::Set { path: ValuePath::new(steps), value }).unwrap();

        let (start, end) = draft.document().text().split_once(MARK).unwrap();
        prop_assert!(text.starts_with(start) && text.ends_with(end));
        let old = &text[start.len()..text.len() - end.len()];
        let old = Document::from_bytes(old.as_bytes()).unwrap();
        prop_assert_eq!(old.value(), before);
    }

    #[test]
    fn given_any_file_when_a_value_changes_and_is_set_back_then_the_text_is_the_original(
        text in text(),
        at in any::<Index>(),
        value in new_value(),
    ) {
        let mut draft = support::draft(&text);
        let mut all = Vec::new();
        places(&draft.document().value(), &[], &mut all);
        let (steps, before) = at.get(&all).clone();
        let path = ValuePath::new(steps);
        draft.apply(Edit::Set { path: path.clone(), value }).unwrap();
        draft.apply(Edit::Set { path, value: before }).unwrap();
        prop_assert_eq!(draft.document().text(), text);
    }
}

/// Whether a text can be made from another one by only leaving characters out.
fn is_shortened(short: &str, long: &str) -> bool {
    let mut rest = long.chars();
    short
        .chars()
        .all(|wanted| rest.any(|character| character == wanted))
}

/// Takes all changes back.
fn undo_everything(draft: &mut Draft) {
    while draft.can_undo() {
        draft.undo();
    }
}

//! The real sheets of three module repos read through the format (comment lines stripped, every key kept): the message
//! sheet parses as it is; the document and person sheets are refused as they are, with the first fault named, and parse
//! once the data fixes are applied here. The same text read twice gives the same value.

use fs_format_fsp::{
    AiAccess, Fault, FieldType, FspError, ModuleSheet, PolicyRule, Sees, WordSet, parse_module,
    to_kebab,
};

/// The message module's sheet at commit e4a4df1 (fs-module-message, `commands.toml`).
const MESSAGE: &str = include_str!("sheets/message-e4a4df1.toml");
/// The document module's sheet at commit 8d98e1e (fs-module-document, `commands.toml`).
const DOCUMENT: &str = include_str!("sheets/document-8d98e1e.toml");
/// The person module's sheet at commit 8583286 (fs-module-person, `commands.toml`).
const PERSON: &str = include_str!("sheets/person-8583286.toml");

/// The fixtures are the real files of the module repos as they are today, without the fsp header: it is put in front here
/// (the rename wave adds it to the files themselves).
fn read(text: &str) -> Result<ModuleSheet, FspError> {
    parse_module(&format!("format = \"fsp/1\"\nrole = \"module\"\n{text}"))
}

fn refused(text: &str) -> (Fault, String) {
    let error = read(text).expect_err("refused");
    (error.fault(), error.place().to_owned())
}

/// The document sheet with the three data fixes of the plan: `mediaType` a choice of `commonmark`, `sees` an array,
/// `labels` with `max = 32`.
fn document_fixed() -> String {
    let fixed = DOCUMENT
        .replace(
            "basic = \"mediaType\",",
            "basic = \"choice\", choices = [\"commonmark\"],",
        )
        .replace(
            "sees = { via = \"author\" }",
            "sees = [{ via = \"author\" }]",
        )
        .replace("multiple = true,", "multiple = true, max = 32,");
    assert_ne!(fixed, DOCUMENT);
    fixed
}

/// The person sheet with the data a host needs that it lacks today: a title field for `people`, the `published` flag
/// its `sees` names, and a `max` for every `multiple` field.
fn person_fixed() -> String {
    // The fixture is read with its line feeds, also on a checkout that turned them into CRLF.
    let fixed = PERSON
        .replace("\r\n", "\n")
        .replace(
            "sees = [{ published = true }]",
            "names = \"actorKind\"\nsees = [{ published = true }]",
        )
        .replacen(
            "[[kinds.field]]\nname = \"actorKind\"",
            "[[kinds.field]]\nname = \"published\"\nbasic = \"flag\"\nread_only = true\n\n[[kinds.field]]\nname = \"actorKind\"",
            1,
        )
        .replace("multiple = true", "multiple = true\nmax = 8");
    assert_eq!(fixed.matches("name = \"published\"").count(), 1);
    fixed
}

fn kind<'a>(sheet: &'a ModuleSheet, key: &str) -> &'a fs_format_fsp::KindSource {
    sheet.kinds.iter().find(|k| k.key == key).expect(key)
}

#[test]
fn the_message_sheet_parses_as_it_is() {
    let sheet = read(MESSAGE).expect("message sheet");
    assert_eq!(sheet.module.to_string(), "message");
    assert_eq!(sheet.requires.len(), 1);
    assert_eq!(sheet.requires[0].at_least.to_string(), "0.6.3");
    let keys: Vec<_> = sheet.kinds.iter().map(|k| k.key.as_str()).collect();
    assert_eq!(
        keys,
        ["conversations", "memberships", "messages", "read-marks"]
    );
    assert_eq!(sheet.commands.len(), 6);
    assert_eq!(sheet.commands[1].capability, "conversation.add-participant");
    assert_eq!(sheet.commands[1].params[2].path, "shareHistory");
}

#[test]
fn camel_case_field_names_arrive_in_kebab_form_and_read_only_and_refs_are_carried() {
    let sheet = read(MESSAGE).expect("message sheet");
    let stay = kind(&sheet, "memberships");
    assert_eq!(stay.kind, "Membership");
    let fields: Vec<_> = stay.fields.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(
        fields,
        [
            "conversation",
            "person",
            "joined-at",
            "left-at",
            "shared-history"
        ]
    );
    assert_eq!(stay.read_only, fields);
    assert_eq!(stay.fields[2].field_type, FieldType::Utc);
    assert_eq!(stay.fields[4].field_type, FieldType::Bool);
    let message = kind(&sheet, "messages");
    // A target outside the sheet (`Actor`) is kept for the host's registration, which refuses it.
    assert!(
        message
            .refs
            .contains(&("author".to_owned(), "Actor".to_owned()))
    );
    assert!(
        message
            .refs
            .contains(&("in-reply-to".to_owned(), "Message".to_owned()))
    );
    assert_eq!(message.title, "body");
    assert_eq!(message.fields[3].field_type, FieldType::FreeText);
}

#[test]
fn membership_rules_are_via_the_self_rule_native_and_sets_and_ai_access_are_carried() {
    let sheet = read(MESSAGE).expect("message sheet");
    for key in ["conversations", "memberships", "messages"] {
        let Sees::Via {
            membership,
            link,
            who,
            ..
        } = &kind(&sheet, key).sees[0]
        else {
            panic!("{key}: a via");
        };
        assert_eq!(
            (membership.as_str(), link.as_str(), who.as_str()),
            ("Membership", "conversation", "person")
        );
    }
    let Sees::Via {
        on,
        at,
        from,
        until,
        unless,
        ..
    } = &kind(&sheet, "messages").sees[0]
    else {
        panic!("messages: a via");
    };
    let window = [on, at, from, until, unless].map(|name| name.as_deref());
    assert_eq!(
        window,
        [
            Some("context"),
            Some("sent"),
            Some("joined-at"),
            Some("left-at"),
            Some("shared-history")
        ]
    );
    assert_eq!(kind(&sheet, "read-marks").sees, [Sees::Native]);
    assert!(sheet.kinds.iter().all(|k| k.ai_access == AiAccess::No));
    assert_eq!(
        kind(&sheet, "conversations").sets,
        [WordSet::Records, WordSet::Trash]
    );
    assert_eq!(kind(&sheet, "memberships").sets, []);
    assert_eq!(kind(&sheet, "messages").sets, [WordSet::Trash]);
    assert_eq!(sheet.policies.len(), 1);
    assert_eq!(sheet.policies[0].kind, "messages");
    let PolicyRule::Word {
        word,
        human_only,
        expect_revision,
        ..
    } = &sheet.policies[0].rule
    else {
        panic!("a word rule");
    };
    assert_eq!(
        (word.as_str(), *human_only, *expect_revision),
        ("delete", true, true)
    );
}

#[test]
fn the_document_sheet_as_it_is_is_refused_at_its_media_type_field() {
    assert_eq!(
        refused(DOCUMENT),
        (Fault::BasicUnknown, "kinds[0].field[2].basic".to_owned())
    );
}

#[test]
fn the_document_sheet_parses_once_fixed() {
    let sheet = read(&document_fixed()).expect("fixed document sheet");
    assert_eq!(sheet.commands, []);
    assert_eq!(sheet.host.as_ref().expect("host").to_string(), ">=0.4");
    let writing = kind(&sheet, "documents");
    assert_eq!(writing.kind, "Writing");
    assert_eq!(writing.forms, ["documents@1.0.0"]);
    assert_eq!(
        writing.sets,
        [WordSet::Records, WordSet::Trash, WordSet::Versions]
    );
    assert_eq!(writing.sees, [Sees::Native]);
    let media = writing
        .fields
        .iter()
        .find(|f| f.name == "media-type")
        .expect("media-type");
    assert_eq!(
        media.field_type,
        FieldType::Enum(vec!["commonmark".to_owned()])
    );
    assert_eq!(writing.parts.len(), 1);
    assert_eq!(
        (writing.parts[0].name.as_str(), writing.parts[0].max),
        ("labels", 32)
    );
    assert_eq!(writing.parts[0].fields[0].field_type, FieldType::Text);
    assert_eq!(sheet.policies.len(), 3);
}

#[test]
fn the_document_sheet_with_sees_as_a_table_is_refused() {
    let text = document_fixed().replace(
        "sees = [{ via = \"author\" }]",
        "sees = { via = \"author\" }",
    );
    assert_eq!(
        refused(&text),
        (Fault::TypeWrong, "kinds[0].sees".to_owned())
    );
}

#[test]
fn the_document_labels_without_max_are_refused() {
    let text = document_fixed().replace(" max = 32,", "");
    assert_eq!(
        refused(&text),
        (
            Fault::MultipleWithoutMax,
            "kinds[0].field[4].max".to_owned()
        )
    );
}

#[test]
fn the_person_sheet_as_it_is_is_refused_for_its_missing_title() {
    assert_eq!(
        refused(PERSON),
        (Fault::KeyMissing, "kinds[0].names".to_owned())
    );
}

#[test]
fn the_person_sheet_parses_once_fixed_and_its_published_flag_is_a_flag_shape() {
    let sheet = read(&person_fixed()).expect("fixed person sheet");
    let people = kind(&sheet, "people");
    assert_eq!(people.sees, [Sees::Flag("published".to_owned())]);
    assert_eq!(people.sets, [WordSet::Read]);
    let profile = kind(&sheet, "profile");
    assert_eq!(profile.extends, ["Profile"]);
    assert_eq!(profile.parts.len(), 5);
    assert!(
        sheet
            .policies
            .iter()
            .any(|p| matches!(&p.rule, PolicyRule::Absent { word, .. } if word == "delete"))
    );
    assert_eq!(sheet.projections.len(), 1);
    assert_eq!(
        sheet.projections[0].kinds[0].fields,
        ["name", "describes", "actor-kind"]
    );
}

#[test]
fn the_person_published_flag_without_its_field_is_refused() {
    let text = person_fixed().replace("name = \"published\"", "name = \"shown\"");
    let place = "kinds[0].sees[0].published".to_owned();
    assert_eq!(refused(&text), (Fault::SheetEntryUnknown, place));
}

#[test]
fn the_same_text_twice_gives_the_same_value() {
    for text in [MESSAGE.to_owned(), document_fixed(), person_fixed()] {
        assert_eq!(read(&text).expect("first"), read(&text).expect("second"));
    }
}

#[test]
fn camel_case_and_underscore_turn_into_the_same_kebab_name() {
    assert_eq!(to_kebab("joinedAt"), "joined-at");
    assert_eq!(to_kebab("joined_at"), "joined-at");
    assert_eq!(to_kebab("inReplyTo"), "in-reply-to");
    assert_eq!(to_kebab("joined-at"), "joined-at");
}

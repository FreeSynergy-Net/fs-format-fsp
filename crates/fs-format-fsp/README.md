# fs-format-fsp

The FreeSynergy.Program format `fsp/1`, ONE file type with two roles: the TEXT of a file in, one checked value out, a `ProgramFile` (role `program`) or a `ModuleSheet` (role `module`). The header is `format = "fsp/1"` then `role = "program" | "module"`; `parse_program` and `parse_module` ask for a role (the kind of the repository) and refuse the other with `role-wrong`; a section of the other role is refused with `section-not-for-role`. The program role also reads `[[components]]` rows (`id`, `min_version`: ids and version floors only). Part
of the `fs-core-format` workspace; layer 0. The crate reads no file.

## What it replaces

1. The sheet types of the object host: `FieldType`, `FieldData`, `PartSource` and `KindSource` of
   `fs-core-object-host` (`module_types.rs`) are defined here. They move in one breaking release of the host: the host
   deletes its own copies and uses these, with no re-export of the old path. `Limits` stays in the host.
2. `KindSource.shared: bool` becomes `KindSource.sees: Sees` (`Owner`, `Shared`, `Flag`, `Via`, `Native`); `KindSource` gains
   `key` (the sheet's kind key), `label`, `sets` (`WordSet`), `ai_access` (`AiAccess`), `extends` and `forms`.
3. Every camel-case field name of a sheet is turned into its kebab form here, once (`joinedAt` is `joined-at`); the
   host never converts a sheet name again.

The module host's reader of the generated catalog (`catalog/commands.json`) is a different file and stays.

## How a host uses it

1. The composition root reads `commands.toml` through the module host's trusted path and calls
   `fs_format_fsp::parse_module(&text)`.
2. The module host takes `sheet.commands`, `sheet.policies` and `sheet.requires` (it registers modules in `requires`
   order).
3. The object host takes `sheet.kinds` (`Vec<KindSource>`) in `register_module`: a value, never a path. It still checks
   what needs the registry or records: a reference target outside the sheet (`reference-target-unknown`), the title
   field being a text field, its own `Limits`, who may set the flag of `Sees::Flag`, the evaluation of `Sees::Via` at read time, the AI ceiling of `ai_access` at
   write, and that a reference points only at a target the writer can read.

## The grammar

The keys of the three module sheets that use the object layer (person, message, document) are the grammar; any other
key is refused as `key-unknown`. `basic` maps `text`, `multilineText`, `dateTime`, `flag`, `choice` and `reference`
onto the closed field types; every other word, `mediaType` among them, is `basic-unknown` and never falls back to text.
A `multiple` field is a part and needs `max` (`multiple-without-max`). `sees` is an array of tables: none or empty is
`Owner`; one `{ <flag field> = true }` is `Flag`; one `{ by = <membership kind key>, of, who, on, at, from, until,
unless }` is `Via`; `Native` is what is left (one `{ by = "self", who }`, one `{ via = <reference field> }`, more than
one entry).

`Via` is one membership hop, checked here: the membership kind is a kind of the same sheet and is not itself seen
through another membership kind (`sees-two-hops`); `of` (link) and `who` are reference fields of the membership kind,
`on` a reference field of the record whose target is the link's target (without `on` the record is the container,
`sees-container-mismatch` otherwise); `at` is a date-time field of the record, `from` and `until` date-time fields of
the membership (all three or none); `unless` is a flag field of the membership, needs the window, and must be in the
membership kind's read-only fields (`sees-unless-not-read-only`), so no generic word ever writes it. A missing field is
`key-missing`, a name of no field `sheet-entry-unknown`, a wrong type `sees-field-type-wrong`.

What the object host must do with `Via`: evaluate it on every read path (get, list, search, count): a person sees a
record when a membership record of `membership` has `link` = the record's container (`on`, or the record itself) and
`who` = the person, and, with a window, `from <= at` and (`until` empty or `at < until`) at READ time against the host's
clock, unless the membership's `unless` flag is set; an AI actor stays bound to the kind's `ai_access`; an unseen record
answers as a missing one. `Native` keeps the generic words owner-only.

A field label is checked as a text key and not carried (the forms show labels).

Every refusal is a `FspError` with a closed `Fault` (a kebab code such as `field-name-twice`) and the key path; its
display escapes the path through `fs_core_format::one_line`, so no raw byte of the sheet reaches a terminal or a log.
Bounds: 128 KiB of text, 64 kinds, 64 fields per kind, 128 commands, 32 params per command, 64 entries per other list,
256 bytes per text value, 1024 rows per part.

Written with AI assistance (Claude), reviewed by the maintainers.

## Declarations of packages

`ServiceSpec` (a service without a standard, with its `HostPattern` list), and the `Declared` question ("do you handle what was found?", answered by `FormatSpec` against a `Finding`) live here, next to the description formats of programs and modules.

# Changelog

## Unreleased

## 0.1.0

- First version under this name: `fs-format-fsp`, moved unchanged from the `fs-core-format` workspace (package, library names and texts renamed; behaviour and rows unchanged). The detailed history is in that repo.
- `on_gone = "clear"` on a reference field (`KindSource::on_gone`, the closed word set `GoneWord`): a READ rule: the column reads empty while the record it points at is in the trash, purged or not visible to the reader; the stored id stays and shows again on restore, nothing is written at trash time, and the owning record stays live; a `required` reference may read empty while its target is gone, it is never written empty. Only on a reference field; an unknown word is `on-gone-unknown`, a non-reference is `on-gone-not-ref`.
- `Declared::answers` takes the media type, not a `Finding`: a format package never depends on a module crate. The finding (which candidates count) is the module `formats` (`fs-formats-finding`); its row that the bytes must prove the type moves there (RULING-formats-module, M1).
- The sheet gains the field key `computed = "actor"` (a closed word set of the host: the column is filled from the stamp of the call; it must also be `word_written`; refusals `computed-unknown`, `computed-not-word-written`) and the kind option `one_per_owner = true` (the host keeps at most one live record of the kind per owner). Reader only: the host side is the object host's. Written with AI help (Claude Sonnet 5.5).
- The header of a file is read through the one reader of our own files (`fs-format-toml`: the first key is `format = "fsp/1"`, nothing else first): one header rule, no second. A wrong version (`fsp/2`, `fsw/1`) and a missing header are now both `format-not-first`; the fault `format-wrong` is gone.

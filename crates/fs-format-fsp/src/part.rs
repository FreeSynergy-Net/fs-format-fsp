//! The two rules a part column can carry besides its type: `names` (a restriction to another column) and the `one-of`
//! group rule.
//!
//! Pattern: Value Object - plain checked data; the format checks that the names exist and fit, the host checks rows.
//!
//! [`OneOf`] means for the host: the group is the union of all listed columns; for a row the select column's word picks
//! one list, whose columns must be set, and every other group column must be empty. A column listed under the selected
//! word only is empty for every other word. The format refuses a listed column that is `required` (the group decides
//! when it is set). A word may list no column (`continue = []`). The shape is `one-of = { select = "flow", groups = { continue = [], goto = ["flow-target"] } }`; the select column is `required`.

/// A column that names a column of a part of the same kind: its value must be a value of the target column in the
/// same container (no on-remove behaviour). Both columns are `text` and the target is `unique`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColumnNames {
    /// The naming column (kebab) of the part that holds this value.
    pub column: String,
    /// The part (kebab) of the target column; may be the part of the naming column.
    pub part: String,
    /// The target column (kebab) of that part.
    pub target: String,
}

/// The `one-of` rule of a part, see the module docs for its meaning at the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OneOf {
    /// The column (kebab) of type choice whose word selects the group.
    pub select: String,
    /// Every choice of the select column, in its order, with the columns (kebab) it lists.
    pub groups: Vec<(String, Vec<String>)>,
}

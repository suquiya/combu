/// Represents a middle-parsed command argument.
#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct Arg {
	/// The raw(original) argument string.
	pub raw: String,
	/// The argument type information.
	pub arg_type_info: ArgKind,
}

/// Represents equal position of a command argument.
type EqPos = usize;
/// Represents Arg's kind. This is used to determine how to parse the argument.
/// Only the `EqPos` is stored for long and short options with values, because the prefix data for long flags is held by `ParseConfig` during parsing.
///
/// ロングフラグPrefixのデータはパース時に`ParseConfig`が持っているので持つ位置はEqの位置だけでよい
#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum ArgKind {
	/// A normal argument without any flag prefix.
	Normal,
	/// A long-only argument prefixed with long flag's prefix.
	LongOnly,
	/// A long argument with a value, prefixed with long flag's prefix.
	HasValueLong(EqPos),
	/// A short-only argument prefixed with short flag's prefix.
	ShortOnly,
	/// A short argument with a value, prefixed with short flag's prefix.
	HasValueShort(EqPos),
}

impl Arg {
	/// Creates a new normal `Arg` with the given raw argument string.
	pub fn normal(raw: String) -> Self {
		Self {
			raw,
			arg_type_info: ArgKind::Normal,
		}
	}
}

/// Represents a middle-parsed command argument.
#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct Arg {
	/// The raw(original) argument string.
	pub raw: String,
	/// The argument type information.
	pub arg_type_info: ArgTypeInfo,
}

type EqPos = usize;
#[derive(Debug, Clone, PartialEq, PartialOrd)]
/// Argの情報
/// ロングフラグPrefixのデータはパース時に`ParseConfig`が持っているので持つ位置はEqの位置だけでよい
pub enum ArgTypeInfo {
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
			arg_type_info: ArgTypeInfo::Normal,
		}
	}
}

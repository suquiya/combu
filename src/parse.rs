use crate::{
	args::Arg, command::RunnableCommand, context::StorableContext, from_impl_to_enum,
	opt::ParsableOpt,
};

/// Struct for parsing command args
/// 引数をパースするための構造体、フラグパターンを格納している
pub struct ParseConfig {
	/// `opt_prefix_pattern` is the character used to denote a opt in the command args
	pub opt_prefix_pattern: char,
	/// Long-opt prefix
	pub long_opt_prefix: String,
	/// equal symbol
	pub equal_symbol: char,
}

impl Default for ParseConfig {
	fn default() -> Self {
		Self {
			opt_prefix_pattern: '-',
			long_opt_prefix: String::from("--"),
			equal_symbol: '=',
		}
	}
}

impl From<char> for ParseConfig {
	fn from(c: char) -> Self {
		Self {
			opt_prefix_pattern: c,
			long_opt_prefix: c.to_string().repeat(2),
			equal_symbol: '=',
		}
	}
}

impl ParseConfig {
	/// Creates a new `Parser` with the specified flag pattern, long flag prefix, and equal symbol.
	pub fn new_with_all_fields(
		opt_prefix_pattern: char,
		long_opt_prefix: String,
		equal_symbol: char,
	) -> Self {
		Self {
			opt_prefix_pattern,
			long_opt_prefix,
			equal_symbol,
		}
	}

	/// Creates a new `ParseConfig` with the specified flag pattern.
	pub fn new(flag_pattern: char) -> Self {
		Self::from(flag_pattern)
	}
}

/// Parse exe path and rest of args from the given iterator. Returns a tuple of exe path and a vector of middle-parsed arguments.
pub fn parse_to_exe_path_and_middle_args<T: Iterator<Item = String>>(
	iter: &mut T,
	config: &ParseConfig,
) -> Option<(String, Vec<Arg>)> {
	let exe_path = iter.next()?;
	let args = args_middle_parse(iter, config);
	Some((exe_path, args))
}

/// Parses a sequence of arguments using the `arg_middle_parse` method.
pub fn args_middle_parse<T: Iterator<Item = String>>(iter: T, config: &ParseConfig) -> Vec<Arg> {
	iter.map(|arg| arg_middle_parse(arg, config)).collect()
}

/// Parses a single argument string into an `Arg` enum variant.
pub fn arg_middle_parse(arg: String, config: &ParseConfig) -> Arg {
	if let Some(stripped) = arg.strip_prefix(&config.long_opt_prefix) {
		if stripped.is_empty() {
			Arg::Normal(arg)
		} else {
			stripped.split_once(config.equal_symbol).map_or_else(
				|| Arg::LongOnly(stripped.to_owned()),
				|(key, value)| Arg::HasValueLong(key.to_string(), value.to_string()),
			)
		}
	} else if let Some(stripped) = arg.strip_prefix(config.opt_prefix_pattern) {
		if stripped.is_empty() {
			Arg::Normal(arg)
		} else {
			stripped.split_once(config.equal_symbol).map_or_else(
				|| Arg::ShortOnly(stripped.to_owned()),
				|(key, value)| Arg::HasValueShort(key.to_string(), value.to_string()),
			)
		}
	} else {
		Arg::Normal(arg)
	}
}

pub fn restore_str_long_opt_with_value(
	opt_name: &str,
	opt_value: &str,
	config: &ParseConfig,
) -> String {
	let mut str = config.long_opt_prefix.clone();
	str.push_str(opt_name);
	str.push(config.equal_symbol);
	str.push_str(opt_value);
	str
}

pub fn restore_str_long_opt(opt_name: &str, config: &ParseConfig) -> String {
	let mut str = config.long_opt_prefix.clone();
	str.push_str(opt_name);
	str
}

pub fn restore_str_short_opt_with_value(
	opt_name: &str,
	opt_value: &str,
	config: &ParseConfig,
) -> String {
	let mut str = config.opt_prefix_pattern.to_string();
	str.push_str(opt_name);
	str.push(config.equal_symbol);
	str.push_str(opt_value);
	str
}

pub fn restore_str_short_opt(opt_name: &str, config: &ParseConfig) -> String {
	let mut str = config.opt_prefix_pattern.to_string();
	str.push_str(opt_name);
	str
}

pub trait ParseError: std::error::Error {
	fn unknown_option() -> Self;
}

#[derive(Debug, Clone, PartialEq)]
pub enum ParseOptError {
	/// Unknown option.
	UnknownOption,
	/// Error parsing a boolean value.
	BoolError(std::str::ParseBoolError),
	/// Error parsing an integer value.
	IntError(std::num::ParseIntError),
	/// Error parsing a float value.
	FloatError(std::num::ParseFloatError),
	/// Error parsing a string value.
	StringError(std::string::ParseError),
}

impl ParseError for ParseOptError {
	fn unknown_option() -> Self {
		Self::UnknownOption
	}
}

impl std::fmt::Display for ParseOptError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::UnknownOption => write!(f, "unknown option"),
			Self::BoolError(e) => write!(f, "{}", e),
			Self::IntError(e) => write!(f, "{}", e),
			Self::FloatError(e) => write!(f, "{}", e),
			Self::StringError(e) => write!(f, "{}", e),
		}
	}
}

impl std::error::Error for ParseOptError {
	fn cause(&self) -> std::option::Option<&dyn std::error::Error> {
		match self {
			Self::UnknownOption => None,
			Self::BoolError(e) => Some(e),
			Self::IntError(e) => Some(e),
			Self::FloatError(e) => Some(e),
			Self::StringError(e) => Some(e),
		}
	}
}

from_impl_to_enum!(
	ParseOptError,
	[std::num::ParseIntError, IntError],
	[std::num::ParseFloatError, FloatError],
	[std::str::ParseBoolError, BoolError]
);

pub fn parse_args<
	Cmd: RunnableCommand<OptVal, OptErr, OptItem, Ctx>,
	Ctx: StorableContext<OptVal, OptErr, OptItem>,
	OptVal,
	OptErr: ParseError,
	OptItem: ParsableOpt<OptVal, OptErr>,
>(
	cmd: Cmd,
	ctx: Ctx,
	config: &ParseConfig,
) -> (Cmd, Ctx) {
	let (mut ctx, args) = ctx.split_args();
	let mut args = args.into_iter();
	let mut narg = args.next();
	while let Some(arg) = narg {
		narg = args.next();
		match &arg {
			Arg::Normal(_) => ctx.push_arg(arg),
			Arg::HasValueLong(opt_key, opt_value) => {
				let opt = get_long_opt(&cmd, &ctx, opt_key);

				if let Some(opt) = opt {
					match opt.parse_with_error(opt_value) {
						Ok(value) => ctx.add_parsed_option(opt.id(), value),
						Err(err) => ctx.push_long_opt_error(arg, err),
					}
				} else {
					ctx.push_long_opt_error(arg, OptErr::unknown_option());
				}
			}
			Arg::HasValueShort(opt_name_str, opt_value) => {
				let mut opt_chars = opt_name_str.chars();

				let mut c = opt_chars.next();
				let mut i = 0;
				while let Some(s) = c {
					let next_c = opt_chars.next();

					let opt = get_short_opt(&cmd, &ctx, &s);
					if let Some(opt) = opt {
						if next_c.is_none() {
							match opt.parse_with_error(opt_value) {
								Ok(value) => ctx.add_parsed_option(opt.id(), value),
								Err(err) => ctx.push_short_opt_error(arg.clone(), i, err),
							}
							break;
						} else {
							if opt.is_bool_option() {
								ctx.add_parsed_option(opt.id(), opt.get_true_value());
							} else {
								match opt.parse_with_error("") {
									Ok(value) => ctx.add_parsed_option(opt.id(), value),
									Err(err) => ctx.push_short_opt_error(arg.clone(), i, err),
								}
							}
						}
					} else {
						ctx.push_short_opt_error(arg.clone(), i, OptErr::unknown_option());
					}
					c = next_c;
					i += 1;
				}
			}
			Arg::LongOnly(opt_key) => {
				let opt = get_long_opt(&cmd, &ctx, opt_key);
				if let Some(opt) = opt {
					// nargによって分岐
					// nargを値としてパースできればそれを値にして格納、現在のnargは値としてパース済みなので次に進めてcontinue
					if let Some(narg_inner) = &narg {
						if let Arg::Normal(inner) = narg_inner
							&& let Some(value) = opt.parse(inner)
						{
							ctx.add_parsed_option(opt.id(), value);
							narg = args.next();
							continue;
						} else if let Arg::LongOnly(opt_str) = narg_inner
							&& opt.get_possibility_long_option_like_value()
							&& let Some(value) = opt.parse(&restore_str_long_opt(opt_str, config))
						{
							ctx.add_parsed_option(opt.id(), value);
							narg = args.next();
							continue;
						} else if let Arg::ShortOnly(opt_str) = narg_inner
							&& opt.get_possibility_short_option_like_value()
							&& let Some(value) = opt.parse(&restore_str_short_opt(opt_str, config))
						{
							ctx.add_parsed_option(opt.id(), value);
							narg = args.next();
							continue;
						} else if let Arg::HasValueLong(opt_key, opt_value) = narg_inner
							&& opt.get_possibility_long_option_like_value()
							&& let Some(value) =
								opt.parse(&restore_str_long_opt_with_value(opt_key, opt_value, config))
						{
							ctx.add_parsed_option(opt.id(), value);
							narg = args.next();
							continue;
						} else if let Arg::HasValueShort(opt_key, opt_value) = narg_inner
							&& opt.get_possibility_short_option_like_value()
							&& let Some(value) = opt.parse(&restore_str_short_opt_with_value(
								opt_key, opt_value, config,
							)) {
							ctx.add_parsed_option(opt.id(), value);
							narg = args.next();
							continue;
						}
					}
					// パースできなければ空文字を値としてパース、nargは進めず次のパースに回す
					if opt.is_bool_option() {
						ctx.add_parsed_option(opt.id(), opt.get_true_value());
					} else {
						match opt.parse_with_error("") {
							Ok(value) => ctx.add_parsed_option(opt.id(), value),
							Err(err) => ctx.push_long_opt_error(arg, err),
						}
					}
				} else {
					ctx.push_long_opt_error(arg, OptErr::unknown_option())
				}
			}
			Arg::ShortOnly(opt_str) => {
				let mut opt_chars = opt_str.chars();

				let mut c = opt_chars.next();
				let mut i = 0;

				while let Some(s) = c {
					let next_c = opt_chars.next();

					let opt = get_short_opt(&cmd, &ctx, &s);
					if let Some(opt) = opt {
						if next_c.is_none() {
							// 最終charのパース
							if let Some(narg_inner) = &narg {
								if let Arg::Normal(inner) = narg_inner
									&& let Some(value) = opt.parse(inner)
								{
									ctx.add_parsed_option(opt.id(), value);
									narg = args.next();
									break;
								} else if let Arg::LongOnly(opt_str) = narg_inner
									&& opt.get_possibility_long_option_like_value()
									&& let Some(value) = opt.parse(&restore_str_long_opt(opt_str, config))
								{
									ctx.add_parsed_option(opt.id(), value);
									narg = args.next();
									break;
								} else if let Arg::ShortOnly(opt_str) = narg_inner
									&& opt.get_possibility_short_option_like_value()
									&& let Some(value) = opt.parse(&restore_str_short_opt(opt_str, config))
								{
									ctx.add_parsed_option(opt.id(), value);
									narg = args.next();
									break;
								} else if let Arg::HasValueLong(opt_key, opt_value) = narg_inner
									&& opt.get_possibility_long_option_like_value()
									&& let Some(value) = opt
										.parse(&restore_str_long_opt_with_value(opt_key, opt_value, config))
								{
									ctx.add_parsed_option(opt.id(), value);
									narg = args.next();
									break;
								} else if let Arg::HasValueShort(opt_key, opt_value) = narg_inner
									&& opt.get_possibility_short_option_like_value()
									&& let Some(value) = opt.parse(&restore_str_short_opt_with_value(
										opt_key, opt_value, config,
									)) {
									ctx.add_parsed_option(opt.id(), value);
									narg = args.next();
									break;
								}
							}

							// パースできなければ空文字を値としてパース、nargは進めず次のパースに回す
							if opt.is_bool_option() {
								ctx.add_parsed_option(opt.id(), opt.get_true_value());
							} else {
								match opt.parse_with_error("") {
									Ok(value) => ctx.add_parsed_option(opt.id(), value),
									Err(err) => ctx.push_short_opt_error(arg.clone(), i, err),
								}
							}
							break;
						} else {
							if opt.is_bool_option() {
								ctx.add_parsed_option(opt.id(), opt.get_true_value());
							} else {
								match opt.parse_with_error("") {
									Ok(value) => ctx.add_parsed_option(opt.id(), value),
									Err(err) => ctx.push_short_opt_error(arg.clone(), i, err),
								}
							}
						}
					} else {
						ctx.push_short_opt_error(arg.clone(), i, OptErr::unknown_option());
					}
					c = next_c;
					i += 1;
				}
			}
		}
	}
	(cmd, ctx)
}

fn get_long_opt<
	'a,
	Cmd: RunnableCommand<OptVal, OptErr, OptItem, Ctx>,
	Ctx: StorableContext<OptVal, OptErr, OptItem>,
	OptVal,
	OptErr: ParseError,
	OptItem: ParsableOpt<OptVal, OptErr>,
>(
	cmd: &'a Cmd,
	ctx: &'a Ctx,
	opt_key: &str,
) -> Option<&'a OptItem> {
	cmd.get_option_by_name_or_long_alias(opt_key)
		.or_else(|| ctx.get_common_option_by_name_or_long_alias(opt_key))
}

fn get_short_opt<
	'a,
	Cmd: RunnableCommand<OptVal, OptErr, OptItem, Ctx>,
	Ctx: StorableContext<OptVal, OptErr, OptItem>,
	OptVal,
	OptErr: ParseError,
	OptItem: ParsableOpt<OptVal, OptErr>,
>(
	cmd: &'a Cmd,
	ctx: &'a Ctx,
	opt_short_key: &char,
) -> Option<&'a OptItem> {
	cmd.get_option_by_short_alias(opt_short_key)
		.or_else(|| ctx.get_common_option_by_short_alias(opt_short_key))
}

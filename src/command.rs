use std::fmt::Debug;

use crate::{
	action::{Action, ActionResult},
	args::ArgKind,
	context::{Context, StorableContext},
	describer::Describer,
	opt::{Opt, OptValue, ParsableOpt},
	parse::{ParseConfig, ParseError, ParseOptError, parse_args, parse_to_exe_path_and_middle_args},
};

/// The struct for command information store and command execution
/// This can be root and edge
/// コマンドの情報格納＆実行用構造体です。root（根）にもedge（葉）にもなりえます。
#[derive(Default, Debug)]
pub struct Command<
	OptVal = OptValue,
	OptErr: ParseError = ParseOptError,
	OptItem: ParsableOpt<OptVal, OptErr> = Opt<OptVal, OptErr>,
	Ctx: StorableContext<OptVal, OptErr, OptItem> = Context<OptVal, OptErr, OptItem>,
> {
	///Command name
	pub name: String,
	///Command action
	pub action: Option<Action<Self, Ctx>>,
	///Command authors
	pub authors: String,
	///Command copyright
	pub copyright: String,
	/// License of command
	pub license: Option<Describer>,
	/// Command description
	pub description: Option<String>,
	///Command usage
	pub usage: String,
	///local options of command
	pub local_options: Vec<OptItem>,
	///common options of command
	pub common_options: Vec<OptItem>,
	///alias for command
	pub alias: Vec<String>,
	///Command version
	pub version: String,
	///container of sub-command
	pub sub: Vec<Self>,

	// Marker for generic type parameters
	_marker_v: std::marker::PhantomData<(OptVal, OptErr, OptItem, Ctx)>,
}

impl<
	OptVal,
	OptErr: ParseError,
	OptItem: ParsableOpt<OptVal, OptErr>,
	Ctx: StorableContext<OptVal, OptErr, OptItem>,
> Command<OptVal, OptErr, OptItem, Ctx>
{
	/// Creates a new command with the given name and no action.
	pub fn new() -> Self {
		Self::with_name(String::new())
	}

	/// Creates a new command with the given name.
	pub fn with_name<T: Into<String>>(name: T) -> Self {
		Self {
			name: name.into(),
			action: None,
			authors: String::new(),
			copyright: String::new(),
			license: None,
			description: None,
			usage: String::new(),
			local_options: Vec::new(),
			common_options: Vec::new(),
			alias: Vec::new(),
			version: String::new(),
			sub: Vec::new(),
			_marker_v: std::marker::PhantomData,
		}
	}

	/// Creates a new command with the given name and base information.
	pub fn with_base<T: Into<String>>(
		name: T,
		authors: T,
		version: T,
		description: T,
		action: Option<Action<Self, Ctx>>,
	) -> Self {
		Self {
			name: name.into(),
			authors: authors.into(),
			copyright: String::new(),
			version: version.into(),
			description: Some(description.into()),
			action,
			usage: String::new(),
			license: None,
			local_options: Vec::new(),
			common_options: Vec::new(),
			alias: Vec::new(),
			sub: Vec::new(),
			_marker_v: std::marker::PhantomData,
		}
	}

	/// Creates a new command with all fields set.
	#[allow(clippy::too_many_arguments)]
	pub fn with_all_fields<T: Into<String>>(
		name: T,
		authors: T,
		copyright: T,
		version: T,
		description: T,
		action: Option<Action<Self, Ctx>>,
		usage: T,
		license: Option<Describer>,
		local_options: Vec<OptItem>,
		common_options: Vec<OptItem>,
		alias: Vec<String>,
		sub: Vec<Self>,
	) -> Self {
		Self {
			name: name.into(),
			authors: authors.into(),
			copyright: copyright.into(),
			version: version.into(),
			description: Some(description.into()),
			action,
			usage: usage.into(),
			license,
			local_options,
			common_options,
			alias,
			sub,
			_marker_v: std::marker::PhantomData,
		}
	}
}

/// A trait for runnable commands.
pub trait RunnableCommand<
	OptVal,
	OptErr: ParseError,
	OptItem: ParsableOpt<OptVal, OptErr>,
	Ctx: StorableContext<OptVal, OptErr, OptItem>,
>: Sized
{
	/// Returns the name of the command.
	fn name(&self) -> &str;

	/// Returns the alias of the command.
	fn alias(&self) -> impl ExactSizeIterator<Item = &String>;

	/// Returns the subcommands of the command.
	fn sub(&self) -> impl ExactSizeIterator<Item = &Self>;

	/// Return true if self has no subcommands.
	fn no_sub(&self) -> bool {
		self.sub().len() == 0
	}

	/// Returns true if matches the command name or alias.
	fn matches_name_or_alias(&self, target: &str) -> bool {
		self.name() == target || self.alias().any(|alias| alias == target)
	}

	/// Returns subcommand position specified by name or alias.
	fn index_sub(&self, name: &str) -> Option<usize> {
		self.sub().position(|sub| sub.matches_name_or_alias(name))
	}

	/// Removes the subcommand from the command and returns it.
	/// If index is out of bounds, it will panic.
	fn take_sub_by_index(&mut self, index: usize) -> Self;

	/// Returns subcommand specified by name or alias.
	fn take_sub(&mut self, name: &str) -> Option<(Self, usize)> {
		let index = self.index_sub(name)?;
		Some((self.take_sub_by_index(index), index))
	}

	/// Get match local option for long command name or long alias. Returns `None` if no match found.
	fn get_local_option_by_name_or_long_alias(&self, long_option: &str) -> Option<&OptItem>;

	/// Get match local option for short alias. Returns `None` if no match found.
	/// If you want to match short name, you should use `get_local_option_by_name_or_long_alias` instead or implement your own this method.
	fn get_local_option_by_short_alias(&self, short_option: &char) -> Option<&OptItem>;

	/// Get match common option for long command name or long alias. Returns `None` if no match found.
	fn get_common_option_by_name_or_long_alias(&self, long_option: &str) -> Option<&OptItem>;

	/// Get match common option for short alias. Returns `None` if no match found.
	/// If you want to match short name, you should use `get_common_option_by_name_or_long_alias` instead or implement your own this method.
	fn get_common_option_by_short_alias(&self, short_option: &char) -> Option<&OptItem>;

	/// Get match option for long command name or long alias. Returns `None` if no match found.
	fn get_option_by_name_or_long_alias(&self, long_option: &str) -> Option<&OptItem> {
		let opt = self.get_local_option_by_name_or_long_alias(long_option);
		match opt {
			Some(_) => opt,
			None => self.get_common_option_by_name_or_long_alias(long_option),
		}
	}

	fn get_option_by_short_alias(&self, short_option: &char) -> Option<&OptItem> {
		let opt = self.get_local_option_by_short_alias(short_option);
		match opt {
			Some(_) => opt,
			None => self.get_common_option_by_short_alias(short_option),
		}
	}

	/// Takes common options of the command and returns them.
	fn take_common_options(&mut self) -> Vec<OptItem>;

	/// Runs the command with the given arguments. parser is default-parser.
	fn run_with_args<T: Iterator<Item = String>>(self, args: T) -> ActionResult<Self, Ctx> {
		self.run_with_parse_config(args, ParseConfig::default())
	}
	/// Runs the command with the given arguments. parser is used to parse the arguments.
	fn run_with_parse_config<T: Iterator<Item = String>>(
		self,
		mut args: T,
		parse_config: ParseConfig,
	) -> ActionResult<Self, Ctx> {
		let (exe_path, middle_args) = parse_to_exe_path_and_middle_args(&mut args, &parse_config)
			.ok_or_else(|| {
				let message = "Failed to parse exe path and arguments".to_string();
				let kind = crate::action::ActionErrorKind::Unexpected;
				crate::action::ActionError::new(message, kind)
			})?;
		// Create a new context with the parsed arguments and exe path.
		// Self has common_options and name, so we don't pass them to the context (run_with_context also has self).
		// コンテキストを作成する。selfにcommon_optionsとnameがあるので、contextに渡さない(`run_with_context`もselfもちであるので)で処理する
		self.run_with_context(
			Ctx::with_init_base(middle_args, exe_path, vec![], vec![]),
			parse_config,
		)
	}

	/// Returns index of subcommand and its argument index in the context if found. Otherwise returns None.
	fn find_sub_index(&self, context: &Ctx) -> Option<(usize, usize)> {
		let mut args_iter = context.args();
		// forでまとめてもよいが、最初にサブコマンドがある場合にほかのチェック処理を通るのが無駄に思えるのでこの形に
		args_iter.next().and_then(|first_arg| {
			if first_arg.arg_type_info == ArgKind::Normal {
				// 最初のArgがNormalの場合、サブコマンドの可能性あり
				self.index_sub(&first_arg.raw).map(|index| (index, 0))
			} else {
				let mut parg = first_arg;
				for (i, arg) in (1..).zip(args_iter) {
					if arg.arg_type_info == ArgKind::Normal {
						// Normal Argが見つかった場合、サブコマンドの可能性あり
						match self.index_sub(&arg.raw) {
							Some(sub_index) => return Some((sub_index, i)),
							None => match parg.arg_type_info {
								ArgKind::LongOnly | ArgKind::ShortOnly => {}
								_ => {
									// そうでないならサブコマンドにマッチするものはなかったとしてNone
									return None;
								}
							},
						}
					}
					parg = arg;
				}
				None
			}
		})
	}

	/// Runs the command with the given context.
	fn run_with_context(
		mut self,
		mut context: Ctx,
		parse_config: ParseConfig,
	) -> ActionResult<Self, Ctx> {
		if self.no_sub() {
			// If there are no subcommands, parse the options and run the action of the current command.
			let (cmd, context) = parse_args(self, context, &parse_config);
			cmd.run_action(context)
		} else {
			// サブコマンドが指定されているかチェックする
			// 一番最初のNormal Argを探し、マッチしない場合、その前に値なしフラグがあるならフラグの値の可能性ありとして次を探す
			// なお簡単のため、上記についてはget_option等でフラグを照らし合わせずArgKindのみで判定する

			// ひとまず最初のArgの処理を実装
			match self.find_sub_index(&context) {
				Some((sub_index, arg_index)) => {
					// サブコマンドが見つかった場合、サブコマンドを取り出して、そのサブコマンドに処理を委譲する
					let sub_cmd = self.take_sub_by_index(sub_index);

					// サブコマンドの名前のArgを削除する
					let _ = context.remove_args(arg_index);
					context.add_route(self.name().to_string());
					context.add_common_options(self.take_common_options());

					sub_cmd.run_with_context(context, parse_config)
				}
				None => {
					let (cmd, context) = parse_args(self, context, &parse_config);
					cmd.run_action(context)
				}
			}
		}
	}

	fn action(&self) -> Option<Action<Self, Ctx>>;

	fn create_no_action_error(cmd: &Self) -> crate::action::ActionError {
		crate::action::ActionError::new(
			"No action registered for ".to_string() + cmd.name(),
			crate::action::ActionErrorKind::NoActionRegistered,
		)
	}

	/// Runs the command action with the given context.
	fn run_action(self, context: Ctx) -> ActionResult<Self, Ctx> {
		if let Some(action) = self.action() {
			action(self, context)
		} else {
			Err(Self::create_no_action_error(&self))
		}
	}
}

impl<OptVal, OptErr: ParseError, OptItem: ParsableOpt<OptVal, OptErr>>
	RunnableCommand<OptVal, OptErr, OptItem, Context<OptVal, OptErr, OptItem>>
	for Command<OptVal, OptErr, OptItem, Context<OptVal, OptErr, OptItem>>
{
	fn name(&self) -> &str {
		&self.name
	}

	fn alias(&self) -> impl ExactSizeIterator<Item = &String> {
		self.alias.iter()
	}

	fn sub(&self) -> impl ExactSizeIterator<Item = &Self> {
		self.sub.iter()
	}

	fn take_sub_by_index(&mut self, index: usize) -> Self {
		self.sub.swap_remove(index)
	}

	fn take_common_options(&mut self) -> Vec<OptItem> {
		std::mem::take(&mut self.common_options)
	}

	fn action(&self) -> Option<Action<Self, Context<OptVal, OptErr, OptItem>>> {
		self.action
	}

	fn get_local_option_by_name_or_long_alias(&self, long_option: &str) -> Option<&OptItem> {
		self
			.local_options
			.iter()
			.find(|opt| opt.match_long_call(long_option))
	}

	fn get_local_option_by_short_alias(&self, short_option: &char) -> Option<&OptItem> {
		self
			.local_options
			.iter()
			.find(|opt| opt.match_short_call(short_option))
	}

	fn get_common_option_by_name_or_long_alias(&self, long_option: &str) -> Option<&OptItem> {
		self
			.common_options
			.iter()
			.rfind(|opt| opt.match_long_call(long_option))
	}

	fn get_common_option_by_short_alias(&self, short_option: &char) -> Option<&OptItem> {
		self
			.common_options
			.iter()
			.rfind(|opt| opt.match_short_call(short_option))
	}

	fn find_sub_index(&self, context: &Context<OptVal, OptErr, OptItem>) -> Option<(usize, usize)> {
		let args_slice = context.args_slice();
		let mut args_iter = args_slice.iter();
		args_iter.next().and_then(|first_arg| {
			if first_arg.arg_type_info == ArgKind::Normal {
				self.index_sub(&first_arg.raw).map(|index| (index, 0))
			} else {
				let mut offset = 1;
				while let Some(pos) = args_iter.position(|arg| arg.arg_type_info == ArgKind::Normal) {
					offset += pos;
					let arg = &args_slice[offset];
					if let Some(sub_index) = self.index_sub(&arg.raw) {
						return Some((sub_index, offset));
					}
					match args_slice[offset - 1].arg_type_info {
						ArgKind::LongOnly | ArgKind::ShortOnly => {}
						_ => return None,
					}
					offset += pos + 1;
				}
				None
			}
		})
	}
}

use crate::{
	args::Arg,
	opt::{Opt, ParsableOpt},
	parse::{ParseError, ParseOptError},
};

/// Storage information for command execution.
/// This storage raw args, non-flag args, flag values, and etc.
/// コマンドからrunを通ってactionにたどり着くまでの情報およびパース結果を格納する構造体。
/// フラグの値、たどってきたルートなどを保管する。
pub struct Context<
	OptValue = crate::opt::OptValue,
	OptError: ParseError = ParseOptError,
	OptionItem: ParsableOpt<OptValue, OptError> = Opt<OptValue, OptError>,
> {
	/// args (almost raw, recoverable by using parser)
	/// First arg is moved to `exe_path`
	pub raw_args: Vec<Arg>,
	/// non-flag args storage
	pub args: Vec<Arg>,
	/// exe path
	/// This is the first arg of `raw_args`, and is moved to here in parsing
	pub exe_path: String,
	/// command name routes from root to end's parent command.
	pub routes: Vec<String>,
	/// common options of inherited
	pub common_options: Vec<Vec<OptionItem>>,
	/// parsed options
	pub parsed_options: Vec<(String, OptValue)>,
	/// error info list
	pub errors: Vec<(Arg, OptError, Option<usize>)>,
}

impl<OptValue, OptError: ParseError, OptionItem: ParsableOpt<OptValue, OptError>>
	Context<OptValue, OptError, OptionItem>
{
	/// Creates a new `Context` with the given raw args, exe path, and parsed args.
	pub fn new(
		args: Vec<Arg>,
		exe_path: String,
		common_options: Vec<Vec<OptionItem>>,
		routes: Vec<String>,
	) -> Self {
		let raw_args = args;
		let args = raw_args.clone();
		Self {
			raw_args,
			args,
			exe_path,
			routes,
			common_options,
			parsed_options: vec![],
			errors: vec![],
		}
	}

	/// Returns arg's slice
	pub fn args_slice(&self) -> &[Arg] {
		&self.args
	}
}

/// A trait for storing context information.
pub trait StorableContext<
	OptValue,
	OptError: ParseError,
	OptItem: ParsableOpt<OptValue, OptError, OptId>,
	OptId = String,
>: Sized
{
	/// Creates a new `Context` with the given raw args, exe path, and parsed args.
	fn with_init_base(
		args: Vec<Arg>,
		exe_path: String,
		init_common_options: Vec<Vec<OptItem>>,
		routes: Vec<String>,
	) -> Self;

	/// Splits the args from the context and returns a tuple of the context and args (implement trait `IntoIterator<Item = Arg>`).
	fn split_args(self) -> (Self, impl IntoIterator<Item = Arg>);

	/// Returns Args
	fn args(&self) -> impl Iterator<Item = &Arg>;

	/// Remove Arg at specified index and return it.
	/// If out of bounds, it will panic.
	fn remove_args(&mut self, index: usize) -> Arg;

	/// Returns the exe path.
	fn exe_path(&self) -> &str;
	/// Gets the common option by name or long alias. Returns `None` if no match found.
	fn get_common_option_by_name_or_long_alias(&self, long_option: &str) -> Option<&OptItem>;
	/// Gets the common option by short alias. Returns `None` if no match found.
	fn get_common_option_by_short_alias(&self, short_option: &char) -> Option<&OptItem>;

	/// Add arg to args. Mainly for push normal args in parsing.
	fn push_arg(&mut self, arg: Arg);
	/// Returns the command name routes.
	fn add_route(&mut self, route_name: String);
	/// Add common option to common options. Mainly for push common options in parsing.
	fn add_common_options(&mut self, common_options: Vec<OptItem>);

	/// Adds the given parsed option to the context.
	fn add_parsed_option(&mut self, opt: OptId, value: OptValue);
	/// Pushes the given error to the context.
	fn push_long_opt_error(&mut self, arg: Arg, err: OptError);
	/// Pushes the given error to the context. for short alias of option.
	fn push_short_opt_error(&mut self, arg: Arg, index: usize, err: OptError);
}

impl<OptValue, OptError: ParseError, OptItem: ParsableOpt<OptValue, OptError>>
	StorableContext<OptValue, OptError, OptItem> for Context<OptValue, OptError, OptItem>
{
	fn with_init_base(
		args: Vec<Arg>,
		exe_path: String,
		init_common_options: Vec<Vec<OptItem>>,
		routes: Vec<String>,
	) -> Self {
		Self::new(args, exe_path, init_common_options, routes)
	}

	fn split_args(mut self) -> (Self, impl IntoIterator<Item = Arg>) {
		let args = std::mem::take(&mut self.args);
		(self, args)
	}

	fn args(&self) -> impl Iterator<Item = &Arg> {
		self.args.iter()
	}

	fn remove_args(&mut self, index: usize) -> Arg {
		self.args.remove(index)
	}

	fn push_arg(&mut self, arg: Arg) {
		self.args.push(arg);
	}

	fn exe_path(&self) -> &str {
		&self.exe_path
	}

	fn add_route(&mut self, route_name: String) {
		self.routes.push(route_name);
	}

	fn push_long_opt_error(&mut self, arg: Arg, err: OptError) {
		self.errors.push((arg, err, None));
	}

	fn push_short_opt_error(&mut self, arg: Arg, index: usize, err: OptError) {
		self.errors.push((arg, err, Some(index)));
	}

	fn add_parsed_option(&mut self, opt: String, value: OptValue) {
		self.parsed_options.push((opt, value));
	}

	fn add_common_options(&mut self, common_options: Vec<OptItem>) {
		self.common_options.push(common_options);
	}

	fn get_common_option_by_name_or_long_alias(&self, long_option: &str) -> Option<&OptItem> {
		self.common_options.iter().rev().find_map(|common_options| {
			common_options
				.iter()
				.rfind(|opt| opt.match_long_call(long_option))
		})
	}

	fn get_common_option_by_short_alias(&self, short_option: &char) -> Option<&OptItem> {
		self.common_options.iter().rev().find_map(|common_options| {
			common_options
				.iter()
				.rfind(|opt| opt.match_short_call(short_option))
		})
	}
}

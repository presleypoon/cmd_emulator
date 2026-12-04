use std::str::Split;
use wasm_bindgen::JsError;

use crate::{
	CmdState,
	File,
	FileType,
};

/// Runs the `chdir` command
///
/// # Arguments
///
/// * `state` - the state of the cmd we're editing
/// * `cmd` - the command that is typed
/// * `op` - the operator we're using
pub fn chdir(state: &mut CmdState, cmd: &str, op: &str) -> Result<(), JsError> {
	let args: &str = get_cd_args(cmd, op)?;

	if args.trim_start().starts_with("/?") {
		state.history += "Displays the name of or changes the current directory.\n\
											\n\
											CHDIR [/D] [drive:][path]\n\
											CHDIR [..]\n\
											CD [/D] [drive:][path]\n\
											CD [..]\n\
											\n\
											\t..\tSpecifies that you want to change to the parent directory.\n\
											\n\
											Type CD drive: to display the current directory in the specified drive.\n\
											Type CD without parameters to display the current drive and directory.\n\
											\n\
											Use the /D switch to change current drive in addition to changing current \
											directory for a drive.\n\
											\n\
											If Command Extensions are enabled CHDIR changes as follows:\n\
											\n\
											The current directory string is converted to use the same case as the on \
											disk names.\tSo CD C:\\TEMP would actually set the current directory to C:\\\
											Temp if that is the case on disk.\n\
											\n\
											CHDIR command does not treat spaces as delimiters, so it is possible to CD \
											into a subdirectory name that contains a space without surrounding the name \
											with quotes.\tFor example:\n\
											\n\
											\tcd \\winnt\\profiles\\username\\programs\\start menu\n\
											\n\
											is the same as:\n\
											\n\
											\tcd \"\\winnt\\profiles\\username\\programs\\start menu\"\n\
											\n\
											which is what you would have to type if extensions were disabled.\n";
		return Ok(());
	}

	if args.trim().is_empty() {
		state.history += &format!("C:\\{}\n", state.dir);
		return Ok(());
	}

	run_cd(state, &parce_cd_args(args)?)?;

	Ok(())
}

/// Get rid of the op from the string (because it is dyn sized)
///
/// # Arguments
///
/// * `cmd` - the original command
/// * `op` - the operator
fn get_cd_args<'a>(cmd: &'a str, op: &'a str) -> Result<&'a str, JsError> {
	let tmd_cmd: &str = cmd.trim_start();

	if op == "cd" && tmd_cmd.starts_with("cd") {
		Ok(tmd_cmd[2..].trim())
	} else if op == "chdir" && tmd_cmd.starts_with("chdir") {
		Ok(tmd_cmd[5..].trim())
	} else {
		Err(JsError::new(&format!("[{}:{}] Unreachable: invalid case", file!(), line!())))
	}
}

/// Parces the arguments
///
/// # Arguments
///
/// * `args` - the arguemnts that need parcing
///
/// # Returns
///
/// `Result<String, JsError>`, `String` as 1 return value if nothing is wrong
/// `JsError` if something is wrong
fn parce_cd_args(args: &str) -> Result<String, JsError> {
	/// Stores the type of the string
	enum StrT {
		/// We're not in a string
		None,

		/// We're in a string surrounded by double quotes
		DQuote,

		/// We're in a string surrounded by single quotes
		SQuote,
	}

	let mut ret: String = String::new();
	let mut str_t: StrT = StrT::None;
	let mut str_count: usize = 0;

	for c in args.chars() {
		match c {
			'"' => {
				match str_t {
					StrT::None => {
						str_t = StrT::DQuote;
						str_count += 1;
					}
					StrT::DQuote => str_t = StrT::None,
					_ => {}
				}
			}
			'\'' => {
				match str_t {
					StrT::None => {
						str_t = StrT::SQuote;
						str_count += 1;
					}
					StrT::SQuote => str_t = StrT::None,
					_ => {}
				}
			}
			_ => ret.push(c),
		}
	}

	if str_count > 1 {
		Err(JsError::new(&format!("There's too many param: {}", args)))
	} else {
		Ok(ret)
	}
}

/// Preforms the cd command
///
/// # Arguments
///
/// * `state` - the instance of the terminal we're changing
/// * `cd_dir` - the path to the directory we're changing to
///
/// # Returns
///
/// `Result<(), JsError>`, `()` if nothing goes wrong, `JsError` when something is wrong, like [get](CmdState::get).
fn run_cd(state: &mut CmdState, cd_dir: &str) -> Result<(), JsError> {
	let splitted_dir: Split<'_, &str> = cd_dir.split("\\");
	let mut local: File = state.file.get_dir(&state.dir)?;
	let mut local_dir: String = state.dir.clone();

	for (i, this_dir) in splitted_dir.enumerate() {
		if this_dir.is_empty() && i == 0 {
			local = state.file.clone();
			local_dir.clear();
		} else if this_dir == ".." {
			local = match state.find_parent(&local_dir) {
				Ok(file) => file,
				Err(_) => {
					state.history += "The system cannot find the path specified\n";
					return Ok(());
				}
			};
			local_dir = CmdState::find_parent_dir(&local_dir);
		} else {
			match local.content {
				FileType::Str(_) => {
					state.history += "This directory name is invalid.";
					return Ok(());
				}
				FileType::Map(_) => {
					local = match local.get(this_dir)? {
						Some(file) => file,
						None => {
							state.history += "The system cannot find the path specified.\n";
							return Ok(());
						}
					};
					local_dir += &format!("{}\\", this_dir);
				}
			}
		}
	}

	state.dir = local_dir;

	Ok(())
}

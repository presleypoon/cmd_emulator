use std::collections::HashMap;
use crate::{
	CmdState,
	file::{
		File,
		FileType,
	},
};

use wasm_bindgen::JsError;

/// Runs the `mkdir` command
///
/// # Arguments
///
/// * `state` - the state of the cmd we're editing
/// * `cmd` - the command that is typed
/// * `op` - the operator we're using
pub fn mkdir(state: &mut CmdState, cmd: &str, op: &str) -> Result<(), JsError> {
	let new_dir: Vec<String> = parse_md_args(get_md_args(cmd, op)?);
	if new_dir.is_empty() {
		state.history += "The syntax of the command is incorrect.\n";
		return Ok(());
	}
	if new_dir[0] == "/?" {
		state.history += "Creates a directory.\n\
											\n\
											MKDIR [drive:]path\n\
											MD [drive:]path\n\
											\n\
											If Command Extensions are enabled MKDIR changes as follows:\n\
											\n\
											MKDIR creates any intermediate directories in the path, if needed.\n\
											For example, assume \\a does not exist then:\\
											n\n\
											\tmkdir \\a\\b\\c\\d\n\
											\n\
											is the same as:\n\
											\n\
											\tmkdir \\a\n\
											\tchdir \\a\n\
											\tmkdir b\n\
											\tchdir b\n\
											\tmkdir c\n\
											\tchdir c\n\
											\tmkdir d\n\
											\tchdir ..\\..\\..\n\
											\n\
											which is what you would have to type if extensions were disabled.\n";
		return Ok(());
	}
	mk_md_folders(state, new_dir)?;

	Ok(())
}

/// Get rid of the op from the string (because it is dyn sized)
///
/// # Arguments
///
/// * `cmd` - the original command
/// * `op` - the operator
fn get_md_args<'a>(cmd: &'a str, op: &'a str) -> Result<&'a str, JsError> {
	let tmd_cmd: &str = cmd.trim_start();

	if op == "md" && tmd_cmd.starts_with("md") {
		Ok(tmd_cmd[2..].trim())
	} else if op == "mkdir" && tmd_cmd.starts_with("mkdir") {
		Ok(tmd_cmd[5..].trim())
	} else {
		Err(JsError::new("Unreachable: invalid case"))
	}
}

/// Parces the arguments
///
/// # Arguments
///
/// * `args` - the arguments need parcing
///
/// # Returns
///
/// `Vec<String>` - Each string is a path to the new directory
fn parse_md_args(args: &str) -> Vec<String> {
	/// Stores the type of the string
	#[derive(PartialEq)]
	enum StrT {
		/// We're not in a string
		None,

		/// We're in a string surrounded by double quotes
		DQuote,

		/// We're in a string surrounded by single quotes
		SQuote,
	}

	let mut ret: Vec<String> = Vec::new();
	let mut this_str: String = "".to_string();
	let mut str_t: StrT = StrT::None;

	for c in args.chars() {
		match c {
			'"' => {
				match str_t {
					StrT::None => str_t = StrT::DQuote,
					StrT::DQuote => str_t = StrT::None,
					_ => {}
				}
			}
			'\'' => {
				match str_t {
					StrT::None => str_t = StrT::SQuote,
					StrT::SQuote => str_t = StrT::None,
					_ => {}
				}
			}
			' ' => {
				if str_t == StrT::None {
					if this_str.len() == 0 { continue; }
					ret.push(this_str);
					this_str = "".to_string();
				} else {
					this_str.push(c);
				}
			}
			_ => {
				this_str.push(c);
			}
		}
	}

	if this_str.len() != 0 { ret.push(this_str); }
	ret
}

fn mk_md_folders(state: &mut CmdState, new_folders: Vec<String>) -> Result<(), JsError> {
	for this_folder in new_folders {
		if this_folder.contains("\\") {
			let mut path: String = state.dir.clone();

			for this_dir in this_folder.split("\\") {
				state
					.file
					.get_dir(&path)?
					.mk(&this_dir, File { content: FileType::Map(HashMap::new()) })?;

				path += "\\";
				path += this_dir;
			}
		} else {
			state.file.mk(
				&this_folder,
				File { content: FileType::Map(HashMap::new()) }
			)?;
		}
	}

	Ok(())
}

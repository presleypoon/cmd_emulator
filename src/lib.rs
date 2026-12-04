#![allow(rust_analyzer::inactive_code)]

use std::collections::HashMap;
use wasm_bindgen::prelude::*;

/// The file system lives in this
mod file;
use crate::file::*;

/// The `cls` command lives in this
mod cls;
use crate::cls::*;

/// The `chdir` command lives in this
mod chdir;
use crate::chdir::*;

/// The `mkdir` command lives in this
mod mkdir;
use crate::mkdir::*;

#[wasm_bindgen()]
extern "C" {
	fn update(history: &str, command: &str);
	#[wasm_bindgen(js_namespace=console)]
	fn log(s: &str);
}

/// The state the terminal is in
#[wasm_bindgen]
pub struct CmdState {
	/// The directory we are in
	dir: String,

	/// The command in buffer
	command: String,

	/// The past text
	history: String,

	/// The file state
	file: File,
}
#[wasm_bindgen]
impl CmdState {
	/// Gives a new [CmdState] struct
	///
	/// # Returns
	///
	/// [CmdState] - it gives the new [CmdState]
	#[wasm_bindgen(constructor)]
	pub fn new() -> CmdState {
		CmdState {
			dir: "".to_string(),
			command: "".to_string(),
			history: "CMD Emulator [Version 0.3.1rs]\n\
				(c) Presley Poon. All rights reserved.\n\
				If this is an old version, ctrl + f5 (or cmd + shift + r) it\n\
				\n\
				This should run exactly like v0.3.0 (JS) but we're using Rust (via WASM) now, the rs tag will be remove along with this line in the next update (and I lied, I just notice index.html is not where the page can recognised so I updated README.md and also this, with Cargo.toml)
				\n\
				C:\\"
				.to_string(),
			file: File::new(
				FileType::Map(
					HashMap::new()
				)
			),
		}
	}

	/// When a key is pressed, JS will call this function to tell us which key is pressed and we will
	/// act accordingly
	///
	/// # Arguments
	///
	/// * `&mut self` - the state we're changing
	/// * `e` - Type [&str], it is the key pressed from JS
	///
	/// # Returns
	///
	/// `Result<(), JsError> - if anything goes wrong, it will return JsError, otherwise nothing
	#[wasm_bindgen]
	pub fn key_listener(&mut self, e: &str) -> Result<(), JsError> {
		match e {
			"Backspace" => { self.command.pop(); }
			"Enter" => run_command(self)?,
			"Shift" | "" => {}
			_ => {
				if e.len() == 1 {
					self.command += e;
				} else {
					log(&format!("Key: \"{}\" is not supported", e));
				}
			}
		}

		update(&self.history, &self.command);
		Ok(())
	}
}
impl Default for CmdState {
	/// Another way of calling [CmdState::new()]
	///
	/// # Returns
	///
	/// [Self] - it gives the new [CmdState]
	fn default() -> Self {
		Self::new()
	}
}
impl CmdState {
	/// Find the path to dir's parent
	///
	/// # Arguments
	///
	/// * `dir` - the child's path
	///
	/// # Returns
	///
	/// `String` - the path to dir's parent
	fn find_parent_dir(dir: &str) -> String {
		let mut folders = dir
			.split("\\")
			.collect::<Vec<&str>>();
		folders.truncate(
			folders
				.len()
				.saturating_sub(2)
		);
		folders.push("");
		folders.join("\\")
	}

	/// Find what its parent contain
	///
	/// # Arguments
	///
	/// * `&self` - the place where we're finding the file
	/// * `dir` - the child's path
	///
	/// # Returns
	///
	/// `Result<File, JsError>` - `File` if suceed is the folder of child's parent, `JsError` if it
	/// failed
	fn find_parent(&self, dir: &str) -> Result<File, JsError> {
		self.file.get_dir(&Self::find_parent_dir(dir))
	}
}

/// Runs the command
///
/// # Arguments
///
/// * `state` - the place where we're running the command
///
/// # Returns
///
/// `Result<(), JsError>` - If the command cannot be ran, error, otherwise return nothing
fn run_command(state: &mut CmdState) -> Result<(), JsError> {
	let command: &str = &state.command.clone();
	state.history += &format!(">{}\n", command);
	state.command.clear();

	let mut args = command.trim().split(" ");
	let option_op = args.next();

	if let Some(op) = option_op {
		match op {
			"cls" => cls(state, args.collect()),
			"cd" | "chdir" => chdir(state, command, op)?,
			"md" | "mkdir" => mkdir(state, command, op)?,
			"" => {},
			_ => state.history += &format!("Command: \"{}\" is not supported, please make sure it is supported\n", op),
		}
	}

	state.history += &("\nC:\\".to_string() + &state.dir);
	Ok(())
}

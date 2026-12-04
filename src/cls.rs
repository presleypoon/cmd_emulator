use crate::CmdState;

/// Runs the `cls` command
///
/// # Arguments
///
/// * `state` - The state of the cmd we're editing
/// * `args` - The arguments to cls
pub fn cls(state: &mut CmdState, args: Vec<&str>) {
	if args.len() > 1 {
		state.history += "This command only has 0 or 1 arguments";
		return;
	}

	if args.is_empty() {
		state.history.clear();
		return;
	}

	if args[0] != "/?" {
		state.history += &format!("This command is not supported by arguemnt: \"{}\"", args[0]);
		return;
	}

	// args[0] == "/?"
	state.history += "Clears the screen.\n\
	\n\
	CLS\n";
}

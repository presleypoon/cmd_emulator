import init, { CmdState } from '../pkg/cmd_emulator.js';

const TERMINAL = document.getElementById("terminal");

await init();

/**
	* It updates what is on the screen
	*
	* @param {string} history - what was on the screen
	* @param {string} cmd - the command that hasn't submitted
*/
window.update = (history, cmd) => {
	TERMINAL.value = `${history}>${cmd}`;
}

let state = new CmdState();
state.key_listener("");

window.addEventListener('keydown', key_listener);
function key_listener(e) {
	if (e.code === "Space" || e.code === "Backspace")e.preventDefault();
	try {
		state.key_listener(e.key);
	} catch (err) {
		state.histroy += `${err.stack}\ndir: ${state.dir}`;
		TERMINAL.value = history;
		window.removeEventListener('keydown', key_listener);
		throw err;
	}
}

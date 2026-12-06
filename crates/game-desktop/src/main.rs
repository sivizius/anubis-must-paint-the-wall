//! `anubis-must-paint-the-wall`: the game in a window of its own.

use std::process::ExitCode;

use game_desktop::audio::Silent;
use game_desktop::window::{Options, TITLE, run};

const USAGE: &str = "\
Usage: anubis-must-paint-the-wall [--full-screen]

Anubis must paint the wall before nightfall, and before the cat knocks over the bucket.

Options:
  --full-screen  Start in full screen (F or F11 switch it at any time)
  --help         Show this help
  --version      Show the version

Controls: arrow keys or WASD move and climb, Space paints; or hold the mouse
button where Anubis should go. C and Shift+C switch paints, M the music, N the
sound effects, V the gamepad rumble, I shows the credits, P or Esc pause.
Gamepads: stick or d-pad, A or the right trigger paint, shoulder buttons switch
paints, Start pauses, Back the music and Y the sound effects.";

fn main() -> ExitCode {
    let mut options = Options { full_screen: false };
    for argument in std::env::args().skip(1) {
        match argument.as_str() {
            "--full-screen" => options.full_screen = true,
            "--help" | "-h" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "--version" | "-V" => {
                println!("{TITLE} {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            unknown => {
                eprintln!("Unknown option: {unknown}\n\n{USAGE}");
                return ExitCode::FAILURE;
            }
        }
    }
    match run(options, Box::new(Silent)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{TITLE} could not run: {error}");
            ExitCode::FAILURE
        }
    }
}

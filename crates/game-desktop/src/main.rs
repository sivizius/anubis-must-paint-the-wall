//! `anubis-must-paint-the-wall`: the game in a window of its own.

// On Windows, release builds are GUI programs: started from the Explorer, they open
// no console window. Their help and errors go to standard output and standard
// error where those lead somewhere (redirected to a file, piped), and otherwise
// to a message box (see `show`). Debug builds keep the console.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::process::ExitCode;

use game_desktop::audio;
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
                show(USAGE, Output::Normal);
                return ExitCode::SUCCESS;
            }
            "--version" | "-V" => {
                show(
                    &format!("{TITLE} {}", env!("CARGO_PKG_VERSION")),
                    Output::Normal,
                );
                return ExitCode::SUCCESS;
            }
            unknown => {
                show(
                    &format!("Unknown option: {unknown}\n\n{USAGE}"),
                    Output::Error,
                );
                return ExitCode::FAILURE;
            }
        }
    }
    match run(options, audio::open()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            show(&format!("{TITLE} could not run: {error}"), Output::Error);
            ExitCode::FAILURE
        }
    }
}

/// Where a message goes: standard output or standard error.
#[derive(Clone, Copy)]
enum Output {
    Normal,
    Error,
}

/// Shows a message on standard output or standard error; on Windows, in a message
/// box if there is neither (a GUI program started without redirection).
fn show(message: &str, output: Output) {
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        let missing = match output {
            Output::Normal => std::io::stdout().as_raw_handle().is_null(),
            Output::Error => std::io::stderr().as_raw_handle().is_null(),
        };
        if missing {
            let message_box = match output {
                Output::Normal => win_msgbox::information::<win_msgbox::Okay>(message),
                Output::Error => win_msgbox::error::<win_msgbox::Okay>(message),
            };
            // Nowhere left to report a failure to.
            let _ = message_box.title(TITLE).show();
            return;
        }
    }
    match output {
        Output::Normal => println!("{message}"),
        Output::Error => eprintln!("{message}"),
    }
}

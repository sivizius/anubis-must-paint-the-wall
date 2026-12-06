//! Records the README's gameplay animation as an animated, lossless WebP:
//!
//! ```sh
//! gameplay-recorder [OUTPUT] [--fps N] [--width N]   default: dist/gameplay.webp, 30 fps, 640 px
//!                   [--frames DIR]                   also save every frame as a PNG there
//! gameplay-recorder --check                          only check that the demo plays to its end
//! ```

use std::fs::{self, File};
use std::io::{self, BufWriter};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use gameplay_recorder::demo::{Demo, STEPS_PER_SECOND};
use gameplay_recorder::{Settings, record_each};

const USAGE: &str =
    "usage: gameplay-recorder [OUTPUT] [--fps N] [--width N] [--frames DIR] | --check";

/// What the command line asks for.
#[derive(Debug, PartialEq)]
enum Command {
    Record {
        output: PathBuf,
        settings: Settings,
        /// Where to save the frames as PNGs, if anywhere.
        frames: Option<PathBuf>,
    },
    Check,
}

fn parse(args: impl IntoIterator<Item = String>) -> Result<Command, String> {
    let mut output = None;
    let mut settings = Settings::default();
    let mut check = false;
    let mut frames = None;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut number = |name: &str| {
            args.next()
                .and_then(|value| value.parse().ok())
                .ok_or_else(|| format!("{name} needs a number"))
        };
        match arg.as_str() {
            "--check" => check = true,
            "--fps" => settings.fps = number("--fps")?,
            "--width" => settings.width = number("--width")?,
            "--frames" => frames = Some(args.next().ok_or("--frames needs a directory")?.into()),
            option if option.starts_with('-') => return Err(format!("unknown option {option}")),
            _ if output.is_none() => output = Some(PathBuf::from(arg)),
            _ => return Err(format!("unexpected argument {arg}")),
        }
    }
    Ok(if check {
        Command::Check
    } else {
        Command::Record {
            output: output.unwrap_or_else(|| PathBuf::from("dist/gameplay.webp")),
            settings,
            frames,
        }
    })
}

fn run(command: Command) -> Result<(), Box<dyn std::error::Error>> {
    match command {
        Command::Check => {
            let mut demo = Demo::new();
            demo.play_to_the_end()?;
            let seconds = f64::from(demo.steps()) / f64::from(STEPS_PER_SECOND);
            println!("The demo plays to its end ({seconds:.1} s).");
        }
        Command::Record {
            output,
            settings,
            frames,
        } => {
            if let Some(directory) = &frames {
                fs::create_dir_all(directory)?;
            }
            let height = settings.height();
            let recording = record_each(settings, |index, rgba| match &frames {
                Some(directory) => save_png(
                    &directory.join(format!("frame-{index:04}.png")),
                    settings.width,
                    height,
                    rgba,
                ),
                None => Ok(()),
            })?;
            if let Some(directory) = output.parent().filter(|path| !path.as_os_str().is_empty()) {
                fs::create_dir_all(directory)?;
            }
            recording.write(BufWriter::new(File::create(&output)?))?;
            println!(
                "{}: {} × {} at {} fps, {:.1} s, {} frames ({} stored), {} KiB; {}",
                output.display(),
                settings.width,
                settings.height(),
                settings.fps,
                recording.length.as_secs_f64(),
                recording.frames_drawn,
                recording.encoder.frame_count(),
                fs::metadata(&output)?.len() / 1024,
                format_args!(
                    "drawing took {:.1} s, encoding {:.1} s.",
                    recording.drawing_time.as_secs_f64(),
                    recording.encoding_time.as_secs_f64(),
                ),
            );
        }
    }
    Ok(())
}

/// Saves RGBA pixels as a PNG.
fn save_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> io::Result<()> {
    let mut encoder = png::Encoder::new(BufWriter::new(File::create(path)?), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(rgba)?;
    writer.finish()?;
    Ok(())
}

fn main() -> ExitCode {
    let command = match parse(std::env::args().skip(1)) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("{message}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    match run(command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("gameplay-recorder: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_args(args: &[&str]) -> Result<Command, String> {
        parse(args.iter().map(|&arg| arg.to_owned()))
    }

    #[test]
    fn records_to_dist_by_default() {
        assert_eq!(
            parse_args(&[]),
            Ok(Command::Record {
                output: PathBuf::from("dist/gameplay.webp"),
                settings: Settings::default(),
                frames: None,
            })
        );
    }

    #[test]
    fn reads_the_options() {
        assert_eq!(
            parse_args(&[
                "--fps", "60", "out.webp", "--width", "800", "--frames", "png"
            ]),
            Ok(Command::Record {
                output: PathBuf::from("out.webp"),
                settings: Settings {
                    width: 800,
                    fps: 60
                },
                frames: Some(PathBuf::from("png")),
            })
        );
        assert_eq!(parse_args(&["--check"]), Ok(Command::Check));
    }

    #[test]
    fn refuses_what_it_does_not_know() {
        assert_eq!(
            parse_args(&["--fps"]),
            Err("--fps needs a number".to_owned())
        );
        assert_eq!(
            parse_args(&["--width", "wide"]),
            Err("--width needs a number".to_owned())
        );
        assert_eq!(
            parse_args(&["--frames"]),
            Err("--frames needs a directory".to_owned())
        );
        assert_eq!(
            parse_args(&["--gif"]),
            Err("unknown option --gif".to_owned())
        );
        assert_eq!(
            parse_args(&["a.webp", "b.webp"]),
            Err("unexpected argument b.webp".to_owned())
        );
    }

    #[test]
    fn checks_the_demo() {
        run(Command::Check).expect("the demo plays to its end");
    }
}

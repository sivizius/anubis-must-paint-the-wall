//! Records the whole demo, small and at a low frame rate (drawing is slow
//! without optimisations), and reads the animation back.

use std::io::Cursor;

use gameplay_recorder::demo::{Demo, STEPS_PER_SECOND};
use gameplay_recorder::{Settings, record_each};
use image_webp::{LoopCount, WebPDecoder};

#[test]
fn records_the_whole_demo_as_an_animated_webp() {
    let settings = Settings { width: 160, fps: 5 };
    let mut last_frame = Vec::new();
    let recording = record_each(settings, |_, rgba| {
        last_frame = rgba.to_vec();
        Ok(())
    })
    .expect("recorded");

    let mut demo = Demo::new();
    demo.play_to_the_end().expect("the demo plays to its end");
    let steps_per_frame = STEPS_PER_SECOND / settings.fps;
    let frames = demo.steps().div_ceil(steps_per_frame) as usize;
    assert_eq!(recording.frames_drawn, frames);
    assert!(recording.encoder.frame_count() <= frames);

    let mut bytes = Vec::new();
    recording.write(&mut bytes).expect("written");
    let mut decoder = WebPDecoder::new(Cursor::new(&bytes)).expect("a WebP");
    assert!(decoder.is_animated());
    assert_eq!(decoder.dimensions(), (160, 90));
    assert_eq!(decoder.loop_count(), LoopCount::Forever);
    assert_eq!(
        decoder.num_frames() as usize,
        recording.encoder.frame_count()
    );
    // As long as the demo, to the millisecond.
    let milliseconds =
        u64::from(demo.steps().div_ceil(steps_per_frame)) * 1000 / u64::from(settings.fps);
    assert!(decoder.loop_duration().abs_diff(milliseconds) <= 1);

    // The last frame comes back exactly as it was drawn.
    let mut frame = vec![0; decoder.output_buffer_size().expect("a size")];
    for _ in 0..decoder.num_frames() {
        decoder.read_frame(&mut frame).expect("a frame");
    }
    let rgba: Vec<u8> = if decoder.has_alpha() {
        frame
    } else {
        frame
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|&[red, green, blue]| [red, green, blue, 0xff])
            .collect()
    };
    assert!(rgba == last_frame, "the last frame differs");
}

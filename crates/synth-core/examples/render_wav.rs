//! Writes a one-second A4 sine wave to `target/sine.wav`.
//!
//! Run from the workspace root with `cargo run -p synth-core --example render_wav`.

use synth_core::render_sine;

fn main() -> hound::Result<()> {
    let sample_rate_hz = 48_000_u32;
    let frequency_hz = 440.0;
    let mut samples = vec![0.0; sample_rate_hz as usize];
    render_sine(frequency_hz, sample_rate_hz as f32, &mut samples);

    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: sample_rate_hz,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mut writer = hound::WavWriter::create("target/sine.wav", spec)?;
    let amplitude = i16::MAX as f32;

    for sample in samples {
        writer.write_sample((sample * 0.2 * amplitude) as i16)?;
    }

    writer.finalize()
}

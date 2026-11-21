use synth_core::SineOscillator;

#[test]
fn a_new_oscillator_renders_a_sine_from_phase_zero() {
    let mut oscillator = SineOscillator::default();
    let mut output = [f32::NAN; 480];
    oscillator.render(100.0, 48_000.0, &mut output);

    for (index, expected) in [(0, 0.0), (120, 1.0), (240, 0.0), (360, -1.0)] {
        let actual = output[index];
        assert!(
            (actual - expected).abs() <= 0.0001,
            "sample {index}: expected {expected}, got {actual}"
        );
    }
}

#[test]
fn uneven_blocks_match_a_single_render() {
    let frequency_hz = 440.0;
    let block_sizes = [17, 113, 0, 257, 5, 632];
    let sample_count = block_sizes.iter().sum();

    for sample_rate_hz in [44_100.0, 48_000.0] {
        let mut continuous = vec![f32::NAN; sample_count];
        let mut blocked = vec![f32::NAN; sample_count];
        SineOscillator::default().render(frequency_hz, sample_rate_hz, &mut continuous);

        let mut oscillator = SineOscillator::default();
        let mut start = 0;
        for size in block_sizes {
            let end = start + size;
            oscillator.render(frequency_hz, sample_rate_hz, &mut blocked[start..end]);
            start = end;
        }

        for (index, (&expected, &actual)) in continuous.iter().zip(&blocked).enumerate() {
            assert!(
                (actual - expected).abs() <= 0.00001,
                "at {sample_rate_hz} Hz, sample {index}: expected {expected}, got {actual}"
            );
        }
    }
}

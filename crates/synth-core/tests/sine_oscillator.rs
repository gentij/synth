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

#[test]
fn silence_for_invalid_inputs_does_not_change_the_phase() {
    let mut oscillator = SineOscillator::default();
    let mut reference = SineOscillator::default();
    let mut warmup = [0.0; 17];
    oscillator.render(440.0, 48_000.0, &mut warmup);
    reference.render(440.0, 48_000.0, &mut warmup);

    for (frequency_hz, sample_rate_hz) in [
        (0.0, 48_000.0),
        (-440.0, 48_000.0),
        (24_000.0, 48_000.0),
        (24_001.0, 48_000.0),
        (f32::NAN, 48_000.0),
        (f32::INFINITY, 48_000.0),
        (440.0, 0.0),
        (440.0, -48_000.0),
        (440.0, f32::NAN),
        (440.0, f32::INFINITY),
    ] {
        let mut output = [f32::NAN; 8];
        oscillator.render(frequency_hz, sample_rate_hz, &mut output);
        assert_eq!(
            output, [0.0; 8],
            "expected silence at {frequency_hz} Hz and {sample_rate_hz} samples per second"
        );
    }

    let mut resumed = [f32::NAN; 8];
    let mut expected = [f32::NAN; 8];
    oscillator.render(440.0, 48_000.0, &mut resumed);
    reference.render(440.0, 48_000.0, &mut expected);
    assert_eq!(resumed, expected);
}

#[test]
fn renders_a_frequency_just_below_nyquist() {
    let mut output = [f32::NAN; 8];
    SineOscillator::default().render(23_999.0, 48_000.0, &mut output);

    assert!(output.iter().all(|sample| sample.is_finite()));
    assert!(output.iter().any(|sample| sample.abs() > 0.0001));
}

#[test]
fn reset_restarts_at_phase_zero() {
    let mut oscillator = SineOscillator::default();
    let mut output = [f32::NAN; 17];
    oscillator.render(440.0, 48_000.0, &mut output);
    let first_block = output;

    oscillator.reset();
    oscillator.render(440.0, 48_000.0, &mut output);

    assert_eq!(output, first_block);
}

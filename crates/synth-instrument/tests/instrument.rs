use std::time::Duration;
use synth_core::SineOscillator;
use synth_instrument::{InstrumentParamsParamId, Plugin};
use truce_test::{assertions, driver};

#[test]
fn a_held_note_renders_the_shared_sine_on_both_channels() {
    let result = driver!(Plugin)
        .sample_rate(48_000.0)
        .channels(2)
        .duration(Duration::from_millis(80))
        .script(|script| {
            script.note_on(69, 1.0);
            script.wait_ms(30);
            script.note_off(69);
        })
        .run();

    let mut expected = [0.0; 128];
    SineOscillator::default().render(440.0, 48_000.0, &mut expected);
    for channel in &result.output {
        for (&actual, expected) in channel[..expected.len()].iter().zip(expected) {
            assert!((actual - expected * 0.075).abs() <= 0.00001);
        }
    }
    assert_eq!(result.output.len(), 2);
    assertions::assert_silence_after(&result, Duration::from_millis(40));
}

#[test]
fn each_instance_uses_its_own_gain() {
    let held_note = |script: &mut truce_test::Script| {
        script.note_on(69, 1.0);
    };
    let muted = driver!(Plugin)
        .duration(Duration::from_millis(20))
        .script(|script| {
            script.set_param(InstrumentParamsParamId::Gain, 0.0);
            held_note(script);
        })
        .run();
    let audible = driver!(Plugin)
        .duration(Duration::from_millis(20))
        .script(held_note)
        .run();

    assertions::assert_silence_after(&muted, Duration::ZERO);
    assertions::assert_nonzero_between(&audible, Duration::ZERO, Duration::from_millis(20));
}

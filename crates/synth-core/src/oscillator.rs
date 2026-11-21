use std::f32::consts::TAU;

/// Fills `output` with sine-wave samples, starting at phase zero on each call.
///
/// Frequency is in hertz and sample rate is in samples per second. The caller
/// supplies a positive sample rate and may pass an empty output slice.
pub fn render_sine(frequency_hz: f32, sample_rate_hz: f32, output: &mut [f32]) {
    let phase_step = frequency_hz / sample_rate_hz;

    for (sample_index, sample) in output.iter_mut().enumerate() {
        let phase_step_cycles = (sample_index as f32) * phase_step;
        let angle_radians = phase_step_cycles * TAU;
        *sample = angle_radians.sin();
    }
}

/// A sine oscillator that remembers its phase between calls to `render`.
///
/// `SineOscillator::default()` starts at phase zero.
#[derive(Default)]
pub struct SineOscillator {
    phase_cycles: f32,
}

impl SineOscillator {
    /// Returns the oscillator to phase zero.
    pub fn reset(&mut self) {
        self.phase_cycles = 0.0;
    }

    /// Fills `output` starting at the current phase and saves the phase of
    /// the next sample. An empty buffer leaves the phase unchanged.
    ///
    /// The sample rate must be finite and positive. The frequency must be
    /// finite, greater than zero, and below half the sample rate. Other inputs
    /// produce silence and leave the phase unchanged.
    pub fn render(&mut self, frequency_hz: f32, sample_rate_hz: f32, output: &mut [f32]) {
        let nyquist_hz = sample_rate_hz * 0.5;
        let frequency_is_in_range = frequency_hz > 0.0 && frequency_hz < nyquist_hz;
        if !sample_rate_hz.is_finite() || !frequency_is_in_range {
            output.fill(0.0);
            return;
        }

        let phase_step = frequency_hz / sample_rate_hz;

        for sample in output {
            *sample = (self.phase_cycles * TAU).sin();
            self.phase_cycles += phase_step;
            self.phase_cycles = self.phase_cycles.fract();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SineOscillator;

    #[test]
    fn wrapping_keeps_the_fractional_phase() {
        let mut oscillator = SineOscillator::default();

        // Four steps of three eighths of a cycle leave half a cycle.
        oscillator.render(3.0, 8.0, &mut [0.0; 4]);

        assert_eq!(oscillator.phase_cycles, 0.5);
    }
}

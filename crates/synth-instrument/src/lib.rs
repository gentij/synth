use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use synth_core::SineOscillator;
use truce::prelude::*;
use truce_egui::{EguiEditor, widgets::param_knob};

const AUDITION_HZ: f32 = 440.0;
const PEAK_LEVEL: f32 = 0.15;
static IS_STANDALONE: AtomicBool = AtomicBool::new(false);

#[cfg(feature = "standalone")]
pub fn run_standalone() {
    IS_STANDALONE.store(true, Ordering::Relaxed);
    truce_standalone::run::<Plugin>();
}

#[derive(Params)]
pub struct InstrumentParams {
    #[param(id = 1, name = "Gain", range = "linear(0, 1)", default = 0.5)]
    pub gain: FloatParam,
    #[skip]
    audition: AtomicBool,
}

#[derive(Default)]
pub struct InstrumentState {
    oscillator: SineOscillator,
    held_note: Option<u8>,
    sample_rate_hz: f32,
}

pub struct Instrument;

impl PluginLogic for Instrument {
    type Params = InstrumentParams;
    type DspState = InstrumentState;

    fn bus_layouts() -> Vec<BusLayout> {
        BusLayout::stereo_and_mono_output()
    }

    fn reset(state: &mut InstrumentState, params: &InstrumentParams, config: &AudioConfig) {
        *state = InstrumentState {
            sample_rate_hz: config.sample_rate as f32,
            ..InstrumentState::default()
        };
        params.audition.store(false, Ordering::Relaxed);
    }

    fn process(
        state: &mut InstrumentState,
        params: &InstrumentParams,
        buffer: &mut AudioBuffer,
        events: &EventList,
        _: &mut ProcessContext,
    ) -> ProcessStatus {
        // SYN-06 will apply note events at their individual sample offsets.
        for event in events.iter() {
            match event.body {
                EventBody::NoteOn { note, velocity, .. } if velocity > 0 => {
                    state.held_note = Some(note);
                    state.oscillator.reset();
                }
                EventBody::NoteOff { note, .. } | EventBody::NoteOn { note, .. }
                    if state.held_note == Some(note) =>
                {
                    state.held_note = None;
                }
                EventBody::ControlChange { cc: 120 | 123, .. } => state.held_note = None,
                _ => {}
            }
        }

        let channel_count = buffer.num_output_channels();
        if channel_count == 0 {
            return ProcessStatus::Normal;
        }

        let first_channel = buffer.output(0);
        let playing = state.held_note.is_some() || params.audition.load(Ordering::Relaxed);
        if playing {
            state
                .oscillator
                .render(AUDITION_HZ, state.sample_rate_hz, first_channel);
            let gain = PEAK_LEVEL * params.gain.read();
            for sample in first_channel {
                *sample *= gain;
            }
        } else {
            first_channel.fill(0.0);
        }

        if channel_count > 1 {
            for frame in 0..buffer.num_samples() {
                let sample = buffer.output(0)[frame];
                for channel in 1..channel_count {
                    buffer.output(channel)[frame] = sample;
                }
            }
        }
        ProcessStatus::Normal
    }

    fn editor(params: Arc<InstrumentParams>) -> Box<dyn Editor> {
        let standalone = IS_STANDALONE.load(Ordering::Relaxed);
        let height = if standalone { 190 } else { 150 };
        EguiEditor::new(params, (240, height), move |ui, context| {
            ui.heading("Wavetable Synth");
            if standalone {
                let audition = &context.params().audition;
                let playing = audition.load(Ordering::Relaxed);
                let label = if playing { "Stop A4" } else { "Play A4" };
                if ui.button(label).clicked() {
                    audition.store(!playing, Ordering::Relaxed);
                }
            }
            param_knob(ui, context, InstrumentParamsParamId::Gain, "Gain");
        })
        .into_editor()
    }
}

truce::plugin! {
    logic: Instrument,
    params: InstrumentParams,
}

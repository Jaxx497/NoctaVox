use std::time::Instant;

use spectrum_analyzer::{FrequencyLimit, samples_fft_to_spectrum, windows::hann_window};

const LOW_HZ: f32 = 20.0;
const HIGH_HZ: f32 = 20_000.0;
const PEAK_FLOOR: f32 = 3e-3;
const DECAY_FPS: f32 = 32.0;
const GAIN_DECAY: f32 = 0.99;
const GAIN_FLOOR: f32 = 1e-3;

pub struct SpectrumState {
    bins: Vec<f32>,
    display_bins: Vec<f32>,
    decay_factor: f32,
    bands: Vec<(f32, f32)>,
    band_peaks: Vec<f32>,
    sample_rate: u32,
    last_display_width: usize,
    bins_dirty: bool,
    last_update: Instant,
}

impl SpectrumState {
    pub fn update(&mut self, samples: &[f32], sample_rate: u32) {
        if sample_rate == 0 {
            return;
        }

        let fft_size = super::TAP_BUFFER_CAPACITY;
        let high = HIGH_HZ.min(sample_rate as f32 / 2.0);

        let frames = self.last_update.elapsed().as_secs_f32().min(0.1) * DECAY_FPS;
        self.last_update = Instant::now();
        let decay = self.decay_factor.powf(frames);
        let gain_decay = GAIN_DECAY.powf(frames);

        if self.sample_rate != sample_rate {
            self.sample_rate = sample_rate;
            let freq_resolution = sample_rate as f32 / fft_size as f32;
            self.bands.clear();
            let mut freq = LOW_HZ;
            while freq < high {
                let next = (freq * 1.05).max(freq + freq_resolution);
                self.bands.push((freq, next.min(high)));
                freq = next;
            }
            let n = self.bands.len();
            self.band_peaks.resize(n, PEAK_FLOOR);
            self.bins.resize(n, 0.0);
        }

        if samples.len() < fft_size {
            for bin in self.bins.iter_mut() {
                *bin *= decay;
            }
            return;
        }

        let start = samples.len() - fft_size;
        let windowed = hann_window(&samples[start..]);

        let spectrum = match samples_fft_to_spectrum(
            &windowed,
            self.sample_rate,
            FrequencyLimit::Range(LOW_HZ, high),
            None,
        ) {
            Ok(s) => s,
            Err(_) => {
                for bin in self.bins.iter_mut() {
                    *bin *= decay;
                }
                return;
            }
        };

        let mut data_iter = spectrum.data().iter().peekable();

        for i in 0..self.bands.len() {
            let (lo, hi) = self.bands[i];
            let mut sum = 0.0_f32;
            let mut count = 0_usize;

            while let Some(&(f, m)) = data_iter.peek() {
                let freq_val = f.val();
                if freq_val < lo {
                    data_iter.next();
                } else if freq_val < hi {
                    sum += m.val();
                    count += 1;
                    data_iter.next();
                } else {
                    break;
                }
            }

            let mag = if count > 0 { sum / count as f32 } else { 0.0 };
            let normalized = mag / (fft_size as f32 / 2.0);

            // Per-band auto-gain: instant attack, slow release
            if normalized > self.band_peaks[i] {
                self.band_peaks[i] = normalized;
            } else {
                let floor = GAIN_FLOOR * (1000.0 / lo).min(1.0);
                self.band_peaks[i] = (self.band_peaks[i] * gain_decay).max(floor);
            }

            let relative = (normalized / self.band_peaks[i]).clamp(0.0, 1.0);

            if relative > self.bins[i] {
                self.bins[i] = relative;
            } else {
                self.bins[i] *= decay;
            }
        }

        self.bins_dirty = true;
    }

    pub fn remap_display(&mut self, width: usize) {
        if self.bins.is_empty() || (!self.bins_dirty && self.last_display_width == width) {
            return;
        }

        let num_bins = self.bins.len();
        self.display_bins.resize(width, 0.0);
        self.display_bins
            .iter_mut()
            .enumerate()
            .for_each(|(i, out)| {
                let t = i as f32 / (width - 1).max(1) as f32;
                let src = t * (num_bins - 1) as f32;
                let lo = src.floor() as usize;
                let hi = (lo + 1).min(num_bins - 1);
                let frac = src - lo as f32;
                *out = self.bins[lo] * (1.0 - frac) + self.bins[hi] * frac;
            });
        self.last_display_width = width;
        self.bins_dirty = false;
    }

    pub fn get_display_bins(&self) -> &[f32] {
        &self.display_bins
    }

    pub fn set_decay(&mut self, d: f32) {
        self.decay_factor = d
    }

    pub fn reset(&mut self) {
        let n = self.bands.len();
        self.band_peaks.clear();
        self.band_peaks.resize(n, PEAK_FLOOR);
        self.bins.clear();
        self.bins.resize(n, 0.0);
        self.display_bins.fill(0.0);
        self.bins_dirty = true;
    }
}

impl Default for SpectrumState {
    fn default() -> Self {
        SpectrumState {
            bins: Vec::new(),
            display_bins: Vec::new(),
            band_peaks: Vec::new(),
            bands: Vec::new(),
            decay_factor: 0.85,
            sample_rate: 0,
            last_display_width: 0,
            bins_dirty: false,
            last_update: Instant::now(),
        }
    }
}

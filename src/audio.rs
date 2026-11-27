//! Audio system for Ilumina - simple sound effects for user feedback.

use std::io::Cursor;

/// Sound effect type
#[derive(Clone, Copy, Debug)]
pub enum SoundEffect {
    ColorSelect,  // Ding sound for color selection
    ToolChange,   // Pop sound for tool changes
    FillBucket,   // Whoosh sound for bucket fill
    Save,         // Success sound for saving
    Undo,         // Reverse sound for undo
}

/// Audio manager for playing sound effects
pub struct AudioManager {
    device: Option<()>,
}

impl AudioManager {
    /// Create a new audio manager
    pub fn new() -> Self {
        match rodio::OutputStream::try_default() {
            Ok(_) => {
                Self {
                    device: Some(()),  // Audio device is available
                }
            }
            Err(_) => {
                Self {
                    device: None,
                }
            }
        }
    }

    /// Play a sound effect
    pub fn play(&self, effect: SoundEffect) {
        if self.device.is_none() {
            return; // Audio not available
        }

        // Spawn audio playback in a background thread to avoid blocking UI
        std::thread::spawn(move || {
            let _ = Self::generate_and_play(effect);
        });
    }

    /// Generate and play a sound effect
    fn generate_and_play(effect: SoundEffect) -> Result<(), Box<dyn std::error::Error>> {
        let (_stream, stream_handle) = rodio::OutputStream::try_default()?;
        let sink = rodio::Sink::try_new(&stream_handle)?;

        let samples = match effect {
            SoundEffect::ColorSelect => Self::generate_ding(),
            SoundEffect::ToolChange => Self::generate_pop(),
            SoundEffect::FillBucket => Self::generate_whoosh(),
            SoundEffect::Save => Self::generate_success(),
            SoundEffect::Undo => Self::generate_reverse(),
        };

        let source = rodio::Decoder::new(Cursor::new(samples))?;
        sink.append(source);
        sink.sleep_until_end();

        Ok(())
    }

    /// Generate a "ding" sound (color selection)
    /// Simple sine wave at 523.25 Hz (C5 note) for 150ms
    fn generate_ding() -> Vec<u8> {
        Self::generate_tone(523.25, 150, 0.3)
    }

    /// Generate a "pop" sound (tool change)
    /// Quick fade-out sine wave at 783.99 Hz (G5) for 100ms
    fn generate_pop() -> Vec<u8> {
        Self::generate_tone(783.99, 100, 0.25)
    }

    /// Generate a "whoosh" sound (bucket fill)
    /// Frequency sweep from 400 to 200 Hz over 200ms
    fn generate_whoosh() -> Vec<u8> {
        Self::generate_sweep(400.0, 200.0, 200, 0.3)
    }

    /// Generate a "success" sound (save)
    /// Two tones: 523 Hz then 659 Hz (C5 E5)
    fn generate_success() -> Vec<u8> {
        let mut samples = Self::generate_tone(523.25, 100, 0.3);
        samples.extend(Self::generate_tone(659.25, 150, 0.3));
        samples
    }

    /// Generate a "reverse" sound (undo)
    /// Descending pitch: 659 Hz to 523 Hz over 150ms
    fn generate_reverse() -> Vec<u8> {
        Self::generate_sweep(659.25, 523.25, 150, 0.25)
    }

    /// Generate a simple sine wave tone
    /// frequency: Hz
    /// duration: milliseconds
    /// amplitude: 0.0-1.0
    fn generate_tone(frequency: f32, duration: u32, amplitude: f32) -> Vec<u8> {
        const SAMPLE_RATE: u32 = 44100;
        let sample_count = (SAMPLE_RATE * duration) / 1000;
        let mut samples = Vec::with_capacity((sample_count * 2) as usize);

        for i in 0..sample_count {
            let t = i as f32 / SAMPLE_RATE as f32;
            
            // Fade in/out to avoid clicks
            let fade = if i < SAMPLE_RATE / 10 {
                // Fade in first 100ms
                i as f32 / (SAMPLE_RATE as f32 / 10.0)
            } else if i > sample_count - SAMPLE_RATE / 20 {
                // Fade out last 50ms
                (sample_count - i) as f32 / (SAMPLE_RATE as f32 / 20.0)
            } else {
                1.0
            };

            let value = (2.0 * std::f32::consts::PI * frequency * t).sin() * amplitude * fade;
            let sample = (value * 32767.0) as i16;
            samples.extend_from_slice(&sample.to_le_bytes());
        }

        // WAV header (minimal)
        Self::create_wav_header(samples, SAMPLE_RATE)
    }

    /// Generate a frequency sweep (glissando)
    /// start_freq: Starting frequency in Hz
    /// end_freq: Ending frequency in Hz
    /// duration: milliseconds
    /// amplitude: 0.0-1.0
    fn generate_sweep(
        start_freq: f32,
        end_freq: f32,
        duration: u32,
        amplitude: f32,
    ) -> Vec<u8> {
        const SAMPLE_RATE: u32 = 44100;
        let sample_count = (SAMPLE_RATE * duration) / 1000;
        let mut samples = Vec::with_capacity((sample_count * 2) as usize);

        for i in 0..sample_count {
            let progress = i as f32 / sample_count as f32;
            let frequency = start_freq + (end_freq - start_freq) * progress;
            let t = i as f32 / SAMPLE_RATE as f32;

            // Fade out for entire sweep
            let fade = 1.0 - (i as f32 / sample_count as f32);

            let value = (2.0 * std::f32::consts::PI * frequency * t).sin() * amplitude * fade;
            let sample = (value * 32767.0) as i16;
            samples.extend_from_slice(&sample.to_le_bytes());
        }

        // WAV header
        Self::create_wav_header(samples, SAMPLE_RATE)
    }

    /// Create a minimal WAV file header and append samples
    fn create_wav_header(samples: Vec<u8>, sample_rate: u32) -> Vec<u8> {
        let byte_rate = sample_rate * 2; // 16-bit mono = 2 bytes per sample
        let block_align = 2u16;
        let bits_per_sample = 16u16;

        let mut wav = Vec::new();

        // RIFF header
        wav.extend_from_slice(b"RIFF");
        let chunk_size = 36 + samples.len() as u32;
        wav.extend_from_slice(&chunk_size.to_le_bytes());
        wav.extend_from_slice(b"WAVE");

        // fmt subchunk
        wav.extend_from_slice(b"fmt ");
        wav.extend_from_slice(&16u32.to_le_bytes()); // Subchunk1Size
        wav.extend_from_slice(&1u16.to_le_bytes()); // AudioFormat (1 = PCM)
        wav.extend_from_slice(&1u16.to_le_bytes()); // NumChannels (1 = mono)
        wav.extend_from_slice(&sample_rate.to_le_bytes());
        wav.extend_from_slice(&byte_rate.to_le_bytes());
        wav.extend_from_slice(&block_align.to_le_bytes());
        wav.extend_from_slice(&bits_per_sample.to_le_bytes());

        // data subchunk
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&(samples.len() as u32).to_le_bytes());
        wav.extend_from_slice(&samples);

        wav
    }
}

impl Default for AudioManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_manager_creation() {
        let _manager = AudioManager::new();
        // Should not panic
    }

    #[test]
    fn test_sound_effect_debug() {
        let effect = SoundEffect::ColorSelect;
        println!("{:?}", effect);
    }
}

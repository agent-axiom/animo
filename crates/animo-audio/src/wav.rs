use std::io::Cursor;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AudioError {
    #[error("invalid sample rate: {0}")]
    InvalidSampleRate(u32),
    #[error("wav encoding failed: {0}")]
    Wav(#[from] hound::Error),
    #[error("wav writer did not return bytes")]
    MissingBytes,
}

pub fn encode_wav_i16(samples: &[i16], sample_rate_hz: u32) -> Result<Vec<u8>, AudioError> {
    if sample_rate_hz == 0 {
        return Err(AudioError::InvalidSampleRate(sample_rate_hz));
    }

    let mut cursor = Cursor::new(Vec::new());
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: sample_rate_hz,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    {
        let mut writer = hound::WavWriter::new(&mut cursor, spec)?;
        for sample in samples {
            writer.write_sample(*sample)?;
        }
        writer.finalize()?;
    }
    Ok(cursor.into_inner())
}

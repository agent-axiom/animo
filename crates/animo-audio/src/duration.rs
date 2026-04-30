use crate::AudioError;

pub fn duration_ms(sample_count: usize, sample_rate_hz: u32) -> Result<u64, AudioError> {
    if sample_rate_hz == 0 {
        return Err(AudioError::InvalidSampleRate(sample_rate_hz));
    }
    Ok(((sample_count as u128 * 1000) / sample_rate_hz as u128) as u64)
}

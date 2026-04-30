use std::io::Cursor;

use animo_audio::{duration_ms, encode_wav_i16};

#[test]
fn wav_encoder_round_trips_pcm_metadata() {
    let samples = vec![0_i16, 100, -100, 0];
    let wav = encode_wav_i16(&samples, 16_000).unwrap();

    let reader = hound::WavReader::new(Cursor::new(wav)).unwrap();
    let spec = reader.spec();

    assert_eq!(spec.sample_rate, 16_000);
    assert_eq!(spec.channels, 1);
    assert_eq!(spec.bits_per_sample, 16);
    assert_eq!(reader.duration(), samples.len() as u32);
}

#[test]
fn duration_uses_sample_count_and_rate() {
    assert_eq!(duration_ms(16_000, 16_000).unwrap(), 1_000);
    assert!(duration_ms(1, 0).is_err());
}

use crate::AnimoError;

pub fn normalize_text(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn chunk_text(
    input: &str,
    max_input_chars: usize,
    max_sentence_chars: usize,
) -> Result<Vec<String>, AnimoError> {
    let normalized = normalize_text(input);
    if normalized.is_empty() {
        return Err(AnimoError::InvalidRequest("input is empty".to_string()));
    }
    if normalized.chars().count() > max_input_chars {
        return Err(AnimoError::InputTooLarge);
    }

    let mut chunks = Vec::new();
    let mut current = String::new();
    for ch in normalized.chars() {
        current.push(ch);
        if matches!(ch, '.' | '!' | '?' | ';' | '。' | '！' | '？') {
            push_chunk(&mut chunks, &mut current, max_sentence_chars)?;
        }
    }
    push_chunk(&mut chunks, &mut current, max_sentence_chars)?;
    Ok(chunks)
}

fn push_chunk(
    chunks: &mut Vec<String>,
    current: &mut String,
    max_sentence_chars: usize,
) -> Result<(), AnimoError> {
    let trimmed = current.trim();
    if trimmed.is_empty() {
        current.clear();
        return Ok(());
    }
    if trimmed.chars().count() > max_sentence_chars {
        return Err(AnimoError::InputTooLarge);
    }
    chunks.push(trimmed.to_string());
    current.clear();
    Ok(())
}

use std::{
    collections::BTreeMap,
    fmt::Write,
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{
    extract::State,
    http::header,
    response::{IntoResponse, Response},
};

use crate::app::AppState;

#[derive(Clone, Default)]
pub struct Metrics {
    inner: Arc<Mutex<MetricsState>>,
}

#[derive(Default)]
struct MetricsState {
    http_requests_total: BTreeMap<(u16, String), u64>,
    errors_total: BTreeMap<String, u64>,
    speech_requests_total: BTreeMap<(String, String), u64>,
    input_chars_total: BTreeMap<String, u64>,
    synthesis_seconds_sum: BTreeMap<String, f64>,
    synthesis_seconds_count: BTreeMap<String, u64>,
    audio_duration_seconds_sum: BTreeMap<String, f64>,
    audio_duration_seconds_count: BTreeMap<String, u64>,
    inference_timeouts_total: BTreeMap<String, u64>,
    blocking_tasks_active: i64,
    model_executions_active: BTreeMap<String, i64>,
}

impl Metrics {
    pub fn record_http_response(&self, status: u16, code: impl Into<String>) {
        let mut state = self.inner.lock().expect("metrics lock");
        *state
            .http_requests_total
            .entry((status, code.into()))
            .or_default() += 1;
    }

    pub fn record_error(&self, code: impl Into<String>) {
        let mut state = self.inner.lock().expect("metrics lock");
        *state.errors_total.entry(code.into()).or_default() += 1;
    }

    pub fn record_speech_success(
        &self,
        voice: &str,
        format: &str,
        input_chars: usize,
        synthesis_elapsed: Duration,
        audio_duration_ms: u64,
    ) {
        let mut state = self.inner.lock().expect("metrics lock");
        *state
            .speech_requests_total
            .entry((voice.to_string(), format.to_string()))
            .or_default() += 1;
        *state
            .input_chars_total
            .entry(voice.to_string())
            .or_default() += input_chars as u64;
        *state
            .synthesis_seconds_sum
            .entry(voice.to_string())
            .or_default() += synthesis_elapsed.as_secs_f64();
        *state
            .synthesis_seconds_count
            .entry(voice.to_string())
            .or_default() += 1;
        *state
            .audio_duration_seconds_sum
            .entry(voice.to_string())
            .or_default() += audio_duration_ms as f64 / 1000.0;
        *state
            .audio_duration_seconds_count
            .entry(voice.to_string())
            .or_default() += 1;
    }

    pub fn record_inference_timeout(&self, voice: impl Into<String>) {
        let mut state = self.inner.lock().expect("metrics lock");
        *state
            .inference_timeouts_total
            .entry(voice.into())
            .or_default() += 1;
    }

    pub fn inc_blocking_tasks_active(&self) {
        let mut state = self.inner.lock().expect("metrics lock");
        state.blocking_tasks_active += 1;
    }

    pub fn dec_blocking_tasks_active(&self) {
        let mut state = self.inner.lock().expect("metrics lock");
        state.blocking_tasks_active = state.blocking_tasks_active.saturating_sub(1);
    }

    pub fn inc_model_executions_active(&self, model: impl Into<String>) {
        let mut state = self.inner.lock().expect("metrics lock");
        *state
            .model_executions_active
            .entry(model.into())
            .or_default() += 1;
    }

    pub fn dec_model_executions_active(&self, model: impl Into<String>) {
        let mut state = self.inner.lock().expect("metrics lock");
        let entry = state
            .model_executions_active
            .entry(model.into())
            .or_default();
        *entry = entry.saturating_sub(1);
    }

    pub fn render_prometheus(&self) -> String {
        let state = self.inner.lock().expect("metrics lock");
        let mut output = String::new();

        writeln!(
            output,
            "# HELP animo_http_requests_total HTTP requests by response status and API code."
        )
        .expect("write metrics");
        writeln!(output, "# TYPE animo_http_requests_total counter").expect("write metrics");
        for ((status, code), value) in &state.http_requests_total {
            writeln!(
                output,
                "animo_http_requests_total{{status=\"{status}\",code=\"{}\"}} {value}",
                escape(code)
            )
            .expect("write metrics");
        }

        writeln!(output, "# HELP animo_errors_total Errors by API code.").expect("write metrics");
        writeln!(output, "# TYPE animo_errors_total counter").expect("write metrics");
        for (code, value) in &state.errors_total {
            writeln!(
                output,
                "animo_errors_total{{code=\"{}\"}} {value}",
                escape(code)
            )
            .expect("write metrics");
        }

        writeln!(
            output,
            "# HELP animo_speech_requests_total Successful speech requests."
        )
        .expect("write metrics");
        writeln!(output, "# TYPE animo_speech_requests_total counter").expect("write metrics");
        for ((voice, format), value) in &state.speech_requests_total {
            writeln!(
                output,
                "animo_speech_requests_total{{voice=\"{}\",format=\"{}\"}} {value}",
                escape(voice),
                escape(format)
            )
            .expect("write metrics");
        }

        writeln!(
            output,
            "# HELP animo_input_chars_total Input characters by voice."
        )
        .expect("write metrics");
        writeln!(output, "# TYPE animo_input_chars_total counter").expect("write metrics");
        for (voice, value) in &state.input_chars_total {
            writeln!(
                output,
                "animo_input_chars_total{{voice=\"{}\"}} {value}",
                escape(voice)
            )
            .expect("write metrics");
        }

        writeln!(
            output,
            "# HELP animo_synthesis_seconds Synthesis wall time."
        )
        .expect("write metrics");
        writeln!(output, "# TYPE animo_synthesis_seconds summary").expect("write metrics");
        for (voice, value) in &state.synthesis_seconds_sum {
            let count = state
                .synthesis_seconds_count
                .get(voice)
                .copied()
                .unwrap_or(0);
            writeln!(
                output,
                "animo_synthesis_seconds_sum{{voice=\"{}\"}} {value}",
                escape(voice)
            )
            .expect("write metrics");
            writeln!(
                output,
                "animo_synthesis_seconds_count{{voice=\"{}\"}} {count}",
                escape(voice)
            )
            .expect("write metrics");
        }

        writeln!(
            output,
            "# HELP animo_audio_duration_seconds Generated audio duration."
        )
        .expect("write metrics");
        writeln!(output, "# TYPE animo_audio_duration_seconds summary").expect("write metrics");
        for (voice, value) in &state.audio_duration_seconds_sum {
            let count = state
                .audio_duration_seconds_count
                .get(voice)
                .copied()
                .unwrap_or(0);
            writeln!(
                output,
                "animo_audio_duration_seconds_sum{{voice=\"{}\"}} {value}",
                escape(voice)
            )
            .expect("write metrics");
            writeln!(
                output,
                "animo_audio_duration_seconds_count{{voice=\"{}\"}} {count}",
                escape(voice)
            )
            .expect("write metrics");
        }

        writeln!(
            output,
            "# HELP animo_inference_timeouts_total Inference timeout count."
        )
        .expect("write metrics");
        writeln!(output, "# TYPE animo_inference_timeouts_total counter").expect("write metrics");
        for (voice, value) in &state.inference_timeouts_total {
            writeln!(
                output,
                "animo_inference_timeouts_total{{voice=\"{}\"}} {value}",
                escape(voice)
            )
            .expect("write metrics");
        }

        writeln!(
            output,
            "# HELP animo_blocking_tasks_active Active blocking synthesis tasks."
        )
        .expect("write metrics");
        writeln!(output, "# TYPE animo_blocking_tasks_active gauge").expect("write metrics");
        writeln!(
            output,
            "animo_blocking_tasks_active {}",
            state.blocking_tasks_active
        )
        .expect("write metrics");

        writeln!(
            output,
            "# HELP animo_model_executions_active Active model executions."
        )
        .expect("write metrics");
        writeln!(output, "# TYPE animo_model_executions_active gauge").expect("write metrics");
        for (model, value) in &state.model_executions_active {
            writeln!(
                output,
                "animo_model_executions_active{{model=\"{}\"}} {value}",
                escape(model)
            )
            .expect("write metrics");
        }

        output
    }
}

pub async fn metrics(State(state): State<AppState>) -> Response {
    (
        [(header::CONTENT_TYPE, "text/plain; version=0.0.4")],
        state.metrics.render_prometheus(),
    )
        .into_response()
}

fn escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

use crate::app_state::AppState;
use crate::models::{WeatherDayRecord, WeatherQueryResult};

fn format_opt(value: Option<f64>, unit: &str) -> String {
    match value {
        Some(v) => format!("{v:.1} {unit}"),
        None => String::from("N/A"),
    }
}

fn render_day(day: &WeatherDayRecord) -> String {
    let high = format_opt(day.high_c, "C");
    let low = format_opt(day.low_c, "C");
    let rain = format_opt(day.rain_mm, "mm");

    format!(
        "  - {} [{}] | {} | High: {} | Low: {} | Rain: {}",
        day.date, day.source, day.description, high, low, rain
    )
}

fn render_result(result: Option<&WeatherQueryResult>) -> String {
    match result {
        None => String::from("  No weather result yet."),
        Some(res) => {
            let mut lines = Vec::new();
            lines.push(format!("  Location: {}", res.location));
            for day in &res.days {
                lines.push(render_day(day));
            }
            lines.join("\n")
        }
    }
}

pub fn render_state(state: &AppState) -> String {
    let busy = if state.loading { "Loading..." } else { "Idle" };
    let body = render_result(state.latest_result.as_ref());

    format!(
        "=== Weather App ===\n\
             Input : {}\n\
             State : {} ({})\n\
             {}\n",
        state.input_location, state.status, busy, body
    )
}

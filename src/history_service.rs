use std::fs;
use std::io;

use crate::models::WeatherQueryResult;

pub fn format_history_line(result: &WeatherQueryResult) -> String {
    format!("{} ({} days)", result.location, result.days.len())
}

pub fn save_history(path: &str, entries: &[String]) -> io::Result<()> {
    fs::write(path, entries.join("\n"))
}

fn opt_to_cell(value: Option<f64>) -> String {
    match value {
        Some(v) => format!("{v:.1}"),
        None => String::new(),
    }
}

pub fn export_csv(path: &str, result: &WeatherQueryResult) -> io::Result<()> {
    let mut rows = Vec::new();
    rows.push(String::from(
        "location,date,source,description,high_c,low_c,rain_mm",
    ));

    for day in &result.days {
        let high = opt_to_cell(day.high_c);
        let low = opt_to_cell(day.low_c);
        let rain = opt_to_cell(day.rain_mm);
        let row = format!(
            "\"{}\",{},{},{},{},{},{}",
            result.location, day.date, day.source, day.description, high, low, rain
        );
        rows.push(row);
    }

    fs::write(path, rows.join("\n"))
}

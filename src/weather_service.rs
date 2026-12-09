use crate::models::{LocationQuery, WeatherDayRecord, WeatherQueryRequest, WeatherQueryResult};

pub struct ResolvedLocation {
    pub label: String,
    pub latitude: f64,
    pub longitude: f64,
}

struct OpenMeteoDaily {
    time: Vec<String>,
    temperature_2m_max: Option<Vec<f64>>,
    temperature_2m_min: Option<Vec<f64>>,
    precipitation_sum: Option<Vec<f64>>,
    weather_code: Option<Vec<i32>>,
}

fn expand_f64_vec(values: Option<Vec<f64>>, expected_len: usize) -> Vec<Option<f64>> {
    match values {
        Some(list) if list.len() == expected_len => list.into_iter().map(Some).collect(),
        _ => vec![None; expected_len],
    }
}

fn expand_i32_vec(values: Option<Vec<i32>>, expected_len: usize) -> Vec<Option<i32>> {
    match values {
        Some(list) if list.len() == expected_len => list.into_iter().map(Some).collect(),
        _ => vec![None; expected_len],
    }
}

fn describe_weather_code(code: Option<i32>) -> String {
    let text = match code {
        Some(0) => "Clear sky",
        Some(1..=3) => "Partly cloudy",
        Some(61..=65) => "Rain",
        Some(95..=99) => "Thunderstorm",
        Some(_) => "Other conditions",
        None => "Unavailable",
    };

    String::from(text)
}

fn build_day_records(daily: OpenMeteoDaily, source: &str) -> Vec<WeatherDayRecord> {
    let expected_len = daily.time.len();
    let highs = expand_f64_vec(daily.temperature_2m_max, expected_len);
    let lows = expand_f64_vec(daily.temperature_2m_min, expected_len);
    let rain = expand_f64_vec(daily.precipitation_sum, expected_len);
    let codes = expand_i32_vec(daily.weather_code, expected_len);

    daily
        .time
        .into_iter()
        .enumerate()
        .map(|(index, date)| WeatherDayRecord {
            date,
            high_c: highs[index],
            low_c: lows[index],
            rain_mm: rain[index],
            description: describe_weather_code(codes[index]),
            source: String::from(source),
        })
        .collect()
}

fn mock_api_response(start_date: &str, end_date: &str) -> OpenMeteoDaily {
    OpenMeteoDaily {
        time: vec![String::from(start_date), String::from(end_date)],
        temperature_2m_max: Some(vec![31.5, 30.2]),
        temperature_2m_min: Some(vec![24.1, 23.8]),
        precipitation_sum: None, // API omitted rain — must stay None, not 0.0
        weather_code: Some(vec![1, 61]),
    }
}

fn geocode_city(city: &str, state: &str) -> Result<ResolvedLocation, String> {
    match (
        city.trim().to_lowercase().as_str(),
        state.trim().to_lowercase().as_str(),
    ) {
        ("lagos", "lagos") => Ok(ResolvedLocation {
            label: String::from("Lagos, Lagos"),
            latitude: 6.52,
            longitude: 3.38,
        }),
        ("abuja", "fct") => Ok(ResolvedLocation {
            label: String::from("Abuja, FCT"),
            latitude: 9.07,
            longitude: 7.40,
        }),
        ("austin", "texas") => Ok(ResolvedLocation {
            label: String::from("Austin, Texas"),
            latitude: 30.27,
            longitude: -97.74,
        }),
        ("port harcourt", "rivers") => Ok(ResolvedLocation {
            label: String::from("Port Harcourt, Rivers"),
            latitude: 4.82,
            longitude: 7.05,
        }),
        _ => Err(format!("Could not geocode '{city}, {state}'")),
    }
}

pub fn resolve_location(query: &LocationQuery) -> Result<ResolvedLocation, String> {
    match query {
        LocationQuery::CityState { city, state } => geocode_city(city, state),
        LocationQuery::Coordinates {
            latitude,
            longitude,
        } => Ok(ResolvedLocation {
            label: format!("{latitude:.2}, {longitude:.2}"),
            latitude: *latitude,
            longitude: *longitude,
        }),
    }
}

pub fn build_request_url(
    location: &ResolvedLocation,
    start_date: &str,
    end_date: &str,
    today: &str,
) -> String {
    let base_url = if end_date < today {
        "https://archive-api.open-meteo.com/v1/archive"
    } else {
        "https://api.open-meteo.com/v1/forecast"
    };

    format!(
        "{base_url}?latitude={:.2}&longitude={:.2}&start_date={start_date}&end_date={end_date}",
        location.latitude, location.longitude
    )
}

pub fn fetch_weather(request: WeatherQueryRequest) -> Result<WeatherQueryResult, String> {
    if request.start_date > request.end_date {
        return Err(String::from("Start date must be on or before end date"));
    }

    let resolved = resolve_location(&request.location)?;
    let url = build_request_url(
        &resolved,
        &request.start_date,
        &request.end_date,
        "2026-10-21",
    );

    println!("Prepared request URL: {url}");

    let source = if request.end_date.as_str() < "2026-10-21" {
        "archive"
    } else {
        "forecast"
    };

    let raw_daily = mock_api_response(&request.start_date, &request.end_date);
    let days = build_day_records(raw_daily, source);

    Ok(WeatherQueryResult {
        location: format!(
            "{} ({} to {})",
            resolved.label, request.start_date, request.end_date
        ),
        days,
    })
}

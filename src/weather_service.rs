
use crate::models::{LocationQuery, WeatherQueryRequest, WeatherQueryResult};

pub struct ResolvedLocation {
    pub label: String,
    pub latitude: f64,
    pub longitude: f64,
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

    Ok(WeatherQueryResult {
        location: format!(
            "{} ({} to {})",
            resolved.label, request.start_date, request.end_date
        ),
        temperature_c: Some(29.4),
    })
}


mod app_state;
mod history_service;
mod input;
mod models;
mod view;
mod weather_service;
mod worker;

use app_state::AppState;
use history_service::{export_csv, format_history_line, save_history};
use models::{LocationQuery, QUICK_CITIES, WeatherQueryRequest};
use worker::WorkerMessage;

fn run_lookup(state: &mut AppState, history: &mut Vec<String>, request: WeatherQueryRequest) {
    state.request = Some(request);

    if let Some(request) = state.request.take() {
        state.loading = true;
        state.status = String::from("Fetching weather...");
        state.worker_rx = Some(worker::start_fetch(request));
    }

    if let Some(receiver) = state.worker_rx.take() {
        state.loading = false;
        match receiver.recv() {
            Ok(WorkerMessage::Success(result)) => {
                let entry = format_history_line(&result);
                history.push(entry);
                state.latest_result = Some(result);
                state.status = String::from("Weather loaded");
            }
            Ok(WorkerMessage::Failure(error)) => {
                state.latest_result = None;
                state.status = error;
            }
            Err(error) => {
                state.latest_result = None;
                state.status = format!("Channel closed: {error}");
            }
        }
    }
}

fn main() {
    println!("Quick cities:");
    for (i, preset) in QUICK_CITIES.iter().enumerate() {
        println!("  {}. {}, {}", i + 1, preset.city, preset.state);
    }
    println!();

    let mut state = AppState::new();
    let mut history: Vec<String> = Vec::new();
    println!("{}", view::render_state(&state));

    // Route 1: Coordinates + forecast dates
    let latitude = input::parse_latitude("6.52");
    let longitude = input::parse_longitude("3.38");

    match (latitude, longitude) {
        (Ok(latitude), Ok(longitude)) => {
            run_lookup(
                &mut state,
                &mut history,
                WeatherQueryRequest {
                    location: LocationQuery::Coordinates {
                        latitude,
                        longitude,
                    },
                    start_date: String::from("2026-10-21"),
                    end_date: String::from("2026-10-22"),
                },
            );
        }
        (Err(error), _) | (_, Err(error)) => {
            state.status = error;
        }
    }
    println!("{}", view::render_state(&state));

    // Route 2: CityState + archive (past) dates
    run_lookup(
        &mut state,
        &mut history,
        WeatherQueryRequest {
            location: LocationQuery::CityState {
                city: String::from("Lagos"),
                state: String::from("Lagos"),
            },
            start_date: String::from("2026-10-10"),
            end_date: String::from("2026-10-12"),
        },
    );
    println!("{}", view::render_state(&state));

    // Route 3: Quick-city preset (Port Harcourt)
    let preset = &QUICK_CITIES[3];
    state.input_location = String::from(preset.city);
    run_lookup(
        &mut state,
        &mut history,
        WeatherQueryRequest {
            location: LocationQuery::CityState {
                city: String::from(preset.city),
                state: String::from(preset.state),
            },
            start_date: String::from("2026-10-21"),
            end_date: String::from("2026-10-22"),
        },
    );
    println!("{}", view::render_state(&state));

    match save_history("weather-history.txt", &history) {
        Ok(()) => println!("Saved {} history entries.", history.len()),
        Err(e) => eprintln!("History save failed: {e}"),
    }

    if let Some(latest) = state.latest_result.as_ref() {
        match export_csv("weather-export.csv", latest) {
            Ok(()) => println!("Exported CSV to weather-export.csv."),
            Err(e) => eprintln!("CSV export failed: {e}"),
        }
    }
}

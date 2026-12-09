mod app_state;
mod input;
mod models;
mod view;
mod weather_service;
mod worker;

use app_state::AppState;
use models::{LocationQuery, WeatherQueryRequest};
use worker::WorkerMessage;

fn run_lookup(state: &mut AppState, request: WeatherQueryRequest) {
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
    let mut state = AppState::new();
    println!("{}", view::render_state(&state));

    // Route 1: Coordinates + forecast dates
    let latitude = input::parse_latitude("6.52");
    let longitude = input::parse_longitude("3.38");

    match (latitude, longitude) {
        (Ok(latitude), Ok(longitude)) => {
            run_lookup(
                &mut state,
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
}

mod app_state;
mod input;
mod models;
mod worker;

use app_state::AppState;
use models::{LocationQuery, WeatherQueryRequest};
use worker::WorkerMessage;

fn main() {
    let latitude = input::parse_latitude("6.52");
    let longitude = input::parse_longitude("3.38");
    let mut state = AppState::new();

    match (latitude, longitude) {
        (Ok(latitude), Ok(longitude)) => {
            state.request = Some(WeatherQueryRequest {
                location: LocationQuery::Coordinates {
                    latitude,
                    longitude,
                },
                start_date: String::from("2026-10-21"),
                end_date: String::from("2026-10-22"),
            });
            state.status = String::from("Coordinates validated");
        }
        (Err(error), _) | (_, Err(error)) => {
            state.status = error;
        }
    }

    if let Some(request) = state.request.take() {
        state.loading = true;
        state.status = String::from("Fetching weather in background...");
        state.worker_rx = Some(worker::start_fetch(request));
        println!("While worker runs:\n{state:#?}\n");
    }

    if let Some(receiver) = state.worker_rx.take() {
        state.loading = false;
        match receiver.recv() {
            Ok(WorkerMessage::Success(result)) => {
                state.latest_result = Some(result);
                state.status = String::from("Weather loaded");
            }
            Ok(WorkerMessage::Failure(error)) => {
                state.status = error;
            }
            Err(error) => {
                state.status = format!("Worker channel closed: {error}");
            }
        }
    }

    println!("After worker finishes:\n{state:#?}");
}

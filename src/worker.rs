
use std::sync::mpsc::{self, Receiver};
use std::thread;

use crate::models::{LocationQuery, WeatherQueryRequest, WeatherQueryResult};

#[derive(Debug)]
pub enum WorkerMessage {
    Success(WeatherQueryResult),
    Failure(String),
}

pub fn start_fetch(request: WeatherQueryRequest) -> Receiver<WorkerMessage> {
    let (sender, receiver) = mpsc::channel();

    thread::spawn(move || {
        let message = if request.start_date > request.end_date {
            WorkerMessage::Failure(String::from("Start date must be on or before end date"))
        } else {
            let label = match request.location {
                LocationQuery::CityState { city, state } => format!("{city}, {state}"),
                LocationQuery::Coordinates {
                    latitude,
                    longitude,
                } => format!("{latitude:.2}, {longitude:.2}"),
            };

            let result = WeatherQueryResult {
                location: format!("{label} ({} to {})", request.start_date, request.end_date),
                temperature_c: Some(29.4),
            };

            WorkerMessage::Success(result)
        };

        let _ = sender.send(message);
    });

    receiver
}

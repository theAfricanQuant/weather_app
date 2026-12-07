
use std::sync::mpsc::{self, Receiver};
use std::thread;

use crate::models::{WeatherQueryRequest, WeatherQueryResult};
use crate::weather_service;

#[derive(Debug)]
pub enum WorkerMessage {
    Success(WeatherQueryResult),
    Failure(String),
}

pub fn start_fetch(request: WeatherQueryRequest) -> Receiver<WorkerMessage> {
    let (sender, receiver) = mpsc::channel();

    thread::spawn(move || {
        let message = match weather_service::fetch_weather(request) {
            Ok(result) => WorkerMessage::Success(result),
            Err(error) => WorkerMessage::Failure(error),
        };

        let _ = sender.send(message);
    });

    receiver
}

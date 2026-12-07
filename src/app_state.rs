use std::sync::mpsc::Receiver;

use crate::models::{WeatherQueryRequest, WeatherQueryResult};
use crate::worker::WorkerMessage;

#[derive(Debug)]
pub struct AppState {
    pub input_location: String,
    pub loading: bool,
    pub request: Option<WeatherQueryRequest>,
    pub worker_rx: Option<Receiver<WorkerMessage>>,
    pub latest_result: Option<WeatherQueryResult>,
    pub status: String,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            input_location: String::from("Lagos"),
            loading: false,
            request: None,
            worker_rx: None,
            latest_result: None,
            status: String::from("Ready"),
        }
    }
}

#[derive(Debug)]
pub struct QuickCity {
    pub city: &'static str,
    pub state: &'static str,
}

pub const QUICK_CITIES: [QuickCity; 4] = [
    QuickCity {
        city: "Lagos",
        state: "Lagos",
    },
    QuickCity {
        city: "Abuja",
        state: "FCT",
    },
    QuickCity {
        city: "Austin",
        state: "Texas",
    },
    QuickCity {
        city: "Port Harcourt",
        state: "Rivers",
    },
];

#[derive(Debug)]
pub enum LocationQuery {
    CityState { city: String, state: String },
    Coordinates { latitude: f64, longitude: f64 },
}

#[derive(Debug)]
pub struct WeatherQueryRequest {
    pub location: LocationQuery,
    pub start_date: String,
    pub end_date: String,
}

#[derive(Debug)]
pub struct WeatherDayRecord {
    pub date: String,
    pub high_c: Option<f64>,
    pub low_c: Option<f64>,
    pub rain_mm: Option<f64>,
    pub description: String,
    pub source: String,
}

#[derive(Debug)]
pub struct WeatherQueryResult {
    pub location: String,
    pub days: Vec<WeatherDayRecord>,
}

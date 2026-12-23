use crate::models::{DailyForecast, HourlyForecast, WeatherData};
use chrono::{NaiveDate, NaiveDateTime, Timelike};
use serde::Deserialize;

#[derive(Deserialize)]
struct GeoResponse {
    results: Option<Vec<GeoResult>>,
}

#[derive(Deserialize)]
struct GeoResult {
    name: String,
    latitude: f64,
    longitude: f64,
}

#[derive(Deserialize)]
struct ForecastResponse {
    current: CurrentBlock,
    hourly: HourlyBlock,
    daily: DailyBlock,
}

#[derive(Deserialize)]
struct CurrentBlock {
    temperature_2m: f32,
    apparent_temperature: f32,
    relative_humidity_2m: u8,
    wind_speed_10m: f32,
    weather_code: u16,
}

#[derive(Deserialize)]
struct HourlyBlock {
    time: Vec<String>,
    temperature_2m: Vec<f32>,
    weather_code: Vec<u16>,
}

#[derive(Deserialize)]
struct DailyBlock {
    time: Vec<String>,
    temperature_2m_max: Vec<f32>,
    temperature_2m_min: Vec<f32>,
    weather_code: Vec<u16>,
    sunrise: Vec<String>,
    sunset: Vec<String>,
}

#[derive(Deserialize)]
struct AqiResponse {
    current: Option<AqiCurrent>,
}

#[derive(Deserialize)]
struct AqiCurrent {
    us_aqi: Option<u32>,
}

pub fn wmo_condition(code: u16) -> &'static str {
    match code {
        0 => "Clear",
        1 => "Mainly clear",
        2 => "Partly cloudy",
        3 => "Cloudy",
        45 | 48 => "Foggy",
        51..=57 => "Drizzle",
        61..=65 => "Rain",
        66 | 67 => "Freezing rain",
        71..=77 => "Snow",
        80..=82 => "Showers",
        85 | 86 => "Snow showers",
        95..=99 => "Thunderstorm",
        _ => "Cloudy",
    }
}

fn c_to_f(c: f32) -> f32 {
    (c * 9.0 / 5.0 + 32.0).round()
}

pub async fn fetch_weather(city: &str) -> Result<WeatherData, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .user_agent("Tishrin/1.0")
        .build()
        .map_err(|e| e.to_string())?;

    let geo: GeoResponse = client
        .get("https://geocoding-api.open-meteo.com/v1/search")
        .query(&[("name", city), ("count", "1")])
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let loc = geo
        .results
        .and_then(|mut r| r.drain(..).next())
        .ok_or_else(|| format!("City not found: {city}"))?;

    let fc: ForecastResponse = client
        .get("https://api.open-meteo.com/v1/forecast")
        .query(&[
            ("latitude", loc.latitude.to_string()),
            ("longitude", loc.longitude.to_string()),
            (
                "current",
                "temperature_2m,apparent_temperature,relative_humidity_2m,wind_speed_10m,weather_code".into(),
            ),
            ("hourly", "temperature_2m,weather_code".into()),
            (
                "daily",
                "temperature_2m_max,temperature_2m_min,weather_code,sunrise,sunset".into(),
            ),
            ("timezone", "auto".into()),
            ("forecast_days", "7".into()),
        ])
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let aqi = match client
        .get("https://air-quality-api.open-meteo.com/v1/air-quality")
        .query(&[
            ("latitude", loc.latitude.to_string()),
            ("longitude", loc.longitude.to_string()),
            ("current", "us_aqi".into()),
        ])
        .send()
        .await
    {
        Ok(resp) => resp
            .json::<AqiResponse>()
            .await
            .ok()
            .and_then(|a| a.current)
            .and_then(|c| c.us_aqi),
        Err(_) => None,
    };

    let now_hour = chrono::Local::now().hour();
    let mut hourly = Vec::new();
    for (i, t) in fc.hourly.time.iter().enumerate() {
        if let Ok(dt) = NaiveDateTime::parse_from_str(t, "%Y-%m-%dT%H:%M") {
            if dt.date() >= chrono::Local::now().date_naive()
                && (dt.date() > chrono::Local::now().date_naive() || dt.hour() >= now_hour)
            {
                let h = dt.hour();
                let label = if h == 0 {
                    "12a".into()
                } else if h < 12 {
                    format!("{h}a")
                } else if h == 12 {
                    "12p".into()
                } else {
                    format!("{}p", h - 12)
                };
                let tc = *fc.hourly.temperature_2m.get(i).unwrap_or(&fc.current.temperature_2m);
                let wc = *fc.hourly.weather_code.get(i).unwrap_or(&fc.current.weather_code);
                hourly.push(HourlyForecast {
                    label,
                    temp_c: tc.round(),
                    temp_f: c_to_f(tc),
                    weather_code: wc,
                });
                if hourly.len() >= 8 {
                    break;
                }
            }
        }
    }

    let mut daily = Vec::new();
    for (i, d) in fc.daily.time.iter().enumerate() {
        let day_label = NaiveDate::parse_from_str(d, "%Y-%m-%d")
            .map(|nd| nd.format("%a").to_string())
            .unwrap_or_else(|_| d.clone());
        daily.push(DailyForecast {
            day: if i == 0 { "Today".into() } else { day_label },
            min_c: fc.daily.temperature_2m_min.get(i).copied().unwrap_or(0.0).round(),
            max_c: fc.daily.temperature_2m_max.get(i).copied().unwrap_or(0.0).round(),
            weather_code: fc.daily.weather_code.get(i).copied().unwrap_or(3),
        });
    }

    let sunrise = fc
        .daily
        .sunrise
        .first()
        .and_then(|s| s.split('T').nth(1))
        .unwrap_or("07:00")
        .to_string();
    let sunset = fc
        .daily
        .sunset
        .first()
        .and_then(|s| s.split('T').nth(1))
        .unwrap_or("17:30")
        .to_string();

    Ok(WeatherData {
        city: loc.name,
        temp_c: fc.current.temperature_2m.round(),
        temp_f: c_to_f(fc.current.temperature_2m),
        feels_like_c: fc.current.apparent_temperature.round(),
        humidity: fc.current.relative_humidity_2m,
        wind_kph: fc.current.wind_speed_10m.round(),
        condition: wmo_condition(fc.current.weather_code).into(),
        weather_code: fc.current.weather_code,
        sunrise,
        sunset,
        aqi,
        hourly,
        daily,
        updated_at: chrono::Utc::now().timestamp_millis(),
    })
}

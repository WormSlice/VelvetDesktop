//! Weather from Open-Meteo (free, no key). Only the city the user typed is sent.
use super::http;
use crate::world::{self, Topic};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::cell::Cell;
use std::time::Instant;
use velvet_art::Weather;
use velvet_gfx::window::{post, timer};

pub const FILE: &str = "weather.json";

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Place {
    pub city: String,
    pub lat: f64,
    pub lon: f64,
    pub fahrenheit: bool,
}

thread_local! {
    static LAST: Cell<Option<Instant>> = const { Cell::new(None) };
    static TIMER: Cell<bool> = const { Cell::new(false) };
}

/// Finds up to 6 cities with that name: (what to show, place).
pub fn search(name: &str) -> Vec<(String, Place)> {
    let url = format!("https://geocoding-api.open-meteo.com/v1/search?count=6&language=es&name={}", http::escape(name));
    let Some(v) = http::json(&url) else { return vec![] };
    let list = v["results"].as_array().cloned().unwrap_or_default();
    list.iter()
        .filter_map(|r| {
            let city = r["name"].as_str()?.to_owned();
            let area = [r["admin1"].as_str(), r["country"].as_str()].into_iter().flatten().collect::<Vec<_>>().join(", ");
            Some((format!("{city}, {area}"), Place { city, lat: r["latitude"].as_f64()?, lon: r["longitude"].as_f64()?, fahrenheit: false }))
        })
        .collect()
}

/// Reads the weather if something shows it and the last answer is old.
pub fn check() {
    if !TIMER.with(|t| t.replace(true)) {
        timer(5 * 60_000, true, check);
    }
    if !world::needed(Topic::Weather) || LAST.with(|l| l.get()).is_some_and(|t| t.elapsed().as_secs() < 25 * 60) {
        return;
    }
    reload();
}

pub fn reload() {
    let p: Place = velvet_core::load(FILE);
    if p.city.is_empty() {
        world::update(Topic::Weather, |d| d.weather = None);
        return;
    }
    LAST.with(|l| l.set(Some(Instant::now())));
    super::spawn(move || {
        let w = read(&p);
        post(move || match w {
            Some(w) => world::update(Topic::Weather, |d| d.weather = Some(w)),
            // No connection: try again at the next check.
            None => LAST.with(|l| l.set(None)),
        });
    });
}

fn read(p: &Place) -> Option<Weather> {
    let unit = if p.fahrenheit { "&temperature_unit=fahrenheit" } else { "" };
    let v = http::json(&format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&timezone=auto&forecast_days=7{unit}\
         &current=temperature_2m,apparent_temperature,relative_humidity_2m,wind_speed_10m,weather_code,is_day\
         &hourly=temperature_2m,weather_code&daily=weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset",
        p.lat, p.lon
    ))?;
    parse(&v, &p.city)
}

fn parse(v: &Value, city: &str) -> Option<Weather> {
    let c = &v["current"];
    let num = |v: &Value| v.as_f64().unwrap_or(0.0) as f32;
    // "2026-12-31T07:41"
    let clock = |s: &Value| -> u32 {
        let t = s.as_str().and_then(|s| s.split_once('T')).map(|t| t.1).unwrap_or("0:0");
        t.split_once(':').map(|(h, m)| h.parse().unwrap_or(0) * 60 + m.parse().unwrap_or(0)).unwrap_or(0)
    };
    let (h, d) = (&v["hourly"], &v["daily"]);
    let now = c["time"].as_str()?;
    let from = h["time"].as_array()?.iter().position(|t| t.as_str().is_some_and(|t| t > now)).unwrap_or(0);
    let hours = (from..from + 12)
        .filter_map(|i| Some((clock(h["time"].get(i)?) / 60, num(&h["temperature_2m"][i]), h["weather_code"][i].as_u64()? as u32)))
        .collect();
    let days = (0..7)
        .filter_map(|i| {
            let t = d["time"].get(i)?.as_str()?;
            let n: Vec<i32> = t.split('-').filter_map(|x| x.parse().ok()).collect();
            let week = (velvet_art::epoch_day(*n.first()?, *n.get(1)? as u32, *n.get(2)? as u32) + 3).rem_euclid(7) as u32;
            Some((week, num(&d["temperature_2m_min"][i]), num(&d["temperature_2m_max"][i]), d["weather_code"][i].as_u64()? as u32))
        })
        .collect::<Vec<_>>();
    Some(Weather {
        city: city.into(),
        temp: num(&c["temperature_2m"]),
        feels: num(&c["apparent_temperature"]),
        min: days.first()?.1,
        max: days.first()?.2,
        humidity: num(&c["relative_humidity_2m"]),
        wind: num(&c["wind_speed_10m"]),
        code: c["weather_code"].as_u64()? as u32,
        day: c["is_day"].as_u64() == Some(1),
        sunrise: clock(&d["sunrise"][0]),
        sunset: clock(&d["sunset"][0]),
        hours,
        days,
    })
}

#[test]
fn reads_the_answer() {
    let v: Value = serde_json::from_str(
        r#"{"current":{"time":"2026-12-31T18:45","temperature_2m":12.4,"apparent_temperature":11,"relative_humidity_2m":70,"wind_speed_10m":9.5,"weather_code":3,"is_day":0},
        "hourly":{"time":["2026-12-31T18:00","2026-12-31T19:00","2026-12-31T20:00"],"temperature_2m":[13,12,11],"weather_code":[3,61,0]},
        "daily":{"time":["2026-12-31"],"weather_code":[3],"temperature_2m_max":[15],"temperature_2m_min":[8],"sunrise":["2026-12-31T07:41"],"sunset":["2026-12-31T17:20"]}}"#,
    )
    .unwrap();
    let w = parse(&v, "X").unwrap();
    assert_eq!((w.sunrise, w.sunset, w.days[0].0, w.hours[0]), (461, 1040, 3, (19, 12.0, 61)));
}

use velvet_gfx::Image;

/// What the drawings need to know about the world. The desktop fills it in; previews use `Data::sample`.
#[derive(Clone, Default)]
pub struct Data {
    /// Seconds since the program started.
    pub time: f64,
    pub now: Clock,
    pub music: Music,
    /// 64 bands of what is playing, 0..1.
    pub bands: Vec<f32>,
    pub pc: Pc,
    pub weather: Option<Weather>,
}

/// Local time.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Clock {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    /// 0 = Monday.
    pub weekday: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    pub ms: u32,
}

#[derive(Clone, Default)]
pub struct Music {
    pub active: bool,
    pub playing: bool,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub app: String,
    /// Seconds.
    pub position: f64,
    pub length: f64,
    pub cover: Option<Image>,
    pub accent: Option<velvet_gfx::Color>,
}

#[derive(Clone, Default)]
pub struct Pc {
    pub cpu: f32,
    pub ram: f32,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub disk: f32,
    pub disk_free_gb: f32,
    pub down_kbs: f32,
    pub up_kbs: f32,
    pub battery: Option<f32>,
    pub charging: bool,
    pub volume: f32,
    pub muted: bool,
    pub user: String,
    pub bin_full: bool,
    pub uptime_min: u64,
    pub cpu_log: Vec<f32>,
}

#[derive(Clone, Default, Debug)]
pub struct Weather {
    pub city: String,
    pub temp: f32,
    pub feels: f32,
    pub min: f32,
    pub max: f32,
    pub humidity: f32,
    pub wind: f32,
    /// WMO weather code.
    pub code: u32,
    pub day: bool,
    /// Minutes after midnight.
    pub sunrise: u32,
    pub sunset: u32,
    /// Next hours: (hour, temperature, code).
    pub hours: Vec<(u32, f32, u32)>,
    /// Next days: (weekday, min, max, code).
    pub days: Vec<(u32, f32, f32, u32)>,
}

impl Clock {
    pub const DAYS: [&str; 7] = ["lunes", "martes", "miércoles", "jueves", "viernes", "sábado", "domingo"];
    pub const MONTHS: [&str; 12] =
        ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];

    pub fn weekday_name(&self) -> &'static str {
        Self::DAYS[self.weekday as usize % 7]
    }
    pub fn month_name(&self) -> &'static str {
        Self::MONTHS[(self.month.max(1) - 1) as usize % 12]
    }
    pub fn seconds(&self) -> f32 {
        (self.hour * 3600 + self.minute * 60 + self.second) as f32 + self.ms as f32 / 1000.0
    }
    pub fn leap(&self) -> bool {
        (self.year % 4 == 0 && self.year % 100 != 0) || self.year % 400 == 0
    }
    pub fn month_days(&self) -> u32 {
        month_days(self.year, self.month)
    }
    /// 1..=366
    pub fn day_of_year(&self) -> u32 {
        (1..self.month).map(|m| month_days(self.year, m)).sum::<u32>() + self.day
    }
    /// Days since 1970-01-01.
    pub fn epoch_day(&self) -> i64 {
        epoch_day(self.year, self.month, self.day)
    }
    /// Weekday of the first of this month, 0 = Monday.
    pub fn first_weekday(&self) -> u32 {
        (self.weekday + 35 - (self.day.max(1) - 1) % 7) % 7
    }
    /// Phase of the moon, 0 new .. 0.5 full .. 1 new.
    pub fn moon(&self) -> f32 {
        let days = self.epoch_day() as f64 + self.seconds() as f64 / 86400.0 - 10962.76; // new moon of 6 Jan 2000, 18:14
        (days / 29.530_588_853).rem_euclid(1.0) as f32
    }
}

pub fn month_days(y: i32, m: u32) -> u32 {
    match m {
        2 => 28 + ((y % 4 == 0 && y % 100 != 0) || y % 400 == 0) as u32,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

pub fn epoch_day(y: i32, m: u32, d: u32) -> i64 {
    let y = y as i64 - (m <= 2) as i64;
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m as i64 + if m > 2 { -3 } else { 9 }) + 2) / 5 + d as i64 - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

impl Data {
    /// A made-up afternoon, for previews.
    pub fn sample() -> Data {
        let bands = (0..64).map(|i| (0.25 + 0.75 * ((i as f32 * 0.7).sin() * (i as f32 * 0.23 + 1.0).cos()).abs()) * (1.0 - i as f32 / 90.0)).collect();
        Data {
            time: 12.0,
            now: Clock { year: 2026, month: 12, day: 31, weekday: 3, hour: 18, minute: 42, second: 25, ms: 300 },
            music: Music {
                active: true,
                playing: true,
                title: "Luces de neón".into(),
                artist: "Artista de ejemplo".into(),
                album: "Noches de verano".into(),
                app: "Spotify".into(),
                position: 74.0,
                length: 212.0,
                cover: None,
                accent: Some(velvet_gfx::Color::hex(0xE8634F)),
            },
            bands,
            pc: Pc {
                cpu: 0.23,
                ram: 0.61,
                ram_used_gb: 9.7,
                ram_total_gb: 15.8,
                disk: 0.72,
                disk_free_gb: 134.0,
                down_kbs: 2480.0,
                up_kbs: 310.0,
                battery: Some(0.78),
                charging: false,
                volume: 0.45,
                muted: false,
                user: "Alex".into(),
                bin_full: true,
                uptime_min: 317,
                cpu_log: (0..60).map(|i| 0.25 + 0.18 * (i as f32 * 0.5).sin() * (i as f32 * 0.17).cos()).collect(),
            },
            weather: Some(Weather {
                city: "Lisboa".into(),
                temp: 19.0,
                feels: 18.0,
                min: 13.0,
                max: 22.0,
                humidity: 64.0,
                wind: 14.0,
                code: 2,
                day: true,
                sunrise: 7 * 60 + 12,
                sunset: 19 * 60 + 38,
                hours: (0..12).map(|i| ((18 + i) % 24, 19.0 - i as f32 * 0.6, [2, 3, 61, 1][i as usize % 4])).collect(),
                days: (0..7).map(|i| ((3 + i) % 7, 11.0 + i as f32 % 3.0, 19.0 + (i as f32 * 1.7) % 5.0, [2, 61, 0, 3, 95, 1, 2][i as usize])).collect(),
            }),
        }
    }
}

#[test]
fn calendar() {
    let c = Clock { year: 2026, month: 12, day: 31, weekday: 3, ..Default::default() };
    assert_eq!((c.day_of_year(), c.first_weekday(), epoch_day(1970, 1, 1), epoch_day(2000, 3, 1)), (365, 1, 0, 11017));
    // Full moon on 24 December 2026, 01:28 UTC.
    let full = Clock { year: 2026, month: 12, day: 24, hour: 1, minute: 28, ..Default::default() };
    assert!((full.moon() - 0.5).abs() < 0.03, "{}", full.moon());
}

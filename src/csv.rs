use jiff::civil::Date;
use log::debug;
use serde::{Deserialize, Deserializer};

#[derive(Debug)]
pub struct Usage {
    pub ev_usage: f32,
    pub emporia_usage: f32,
    pub solar_generation: f32,
}

#[derive(Debug, serde::Deserialize)]
struct Record {
    #[serde(
        rename = "Time Bucket (America/New_York)",
        deserialize_with = "from_date"
    )]
    date: Date,

    #[serde(rename = "Vue-Mains_B (kWhs)")]
    mains_b: f32,

    #[serde(rename = "Vue-Mains_C (kWhs)")]
    mains_c: f32,

    #[serde(rename = "Vue-Electric Vehicle/RV-EV (kWhs)")]
    ev: f32,

    #[serde(rename = "Vue-Solar/Generation-Solar (kWhs)")]
    solar: f32,
}

fn from_date<'de, D>(deserializer: D) -> Result<Date, D::Error>
where
    D: Deserializer<'de>,
{
    let s: &str = Deserialize::deserialize(deserializer)?;
    Date::strptime("%m/%d/%Y 00:00:00", s).map_err(serde::de::Error::custom)
}

pub fn read_csv(
    file_path: &str,
    start_date: Date,
    end_date: Date,
) -> Result<Usage, Box<dyn std::error::Error>> {
    let mut reader = csv::Reader::from_path(file_path)?;
    let mut usage = Usage {
        ev_usage: 0.0,
        emporia_usage: 0.0,
        solar_generation: 0.0,
    };
    for result in reader.deserialize() {
        let record: Record = result?;
        debug!("{:?}", record);

        if record.date >= start_date && record.date <= end_date {
            usage.ev_usage += record.ev;
            usage.emporia_usage += record.mains_b + record.mains_c;
            usage.solar_generation += record.solar.abs();
        }
    }

    Ok(usage)
}

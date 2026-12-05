use std::collections::HashMap;

use jiff::civil::Date;
use log::{debug, error, info, warn};
use pdf_inspector::{TextItem, extract_text_with_positions};
use regex::Regex;

#[derive(Debug)]
pub struct Bill {
    pub start_date: Date,
    pub end_date: Date,
    pub total: f32,
    pub kwh: i16,
    pub generation_service_charge: f32,
    pub generation_service_charge_rate: f32,
    pub customer_charge: f32,
    pub distribution_charge: f32,
    pub distribution_charge_rate: f32,
    pub transition_charge: f32,
    pub transition_charge_rate: f32,
    pub transmission_charge: f32,
    pub transmission_charge_rate: f32,
    pub net_meter_recovery_surcharge: f32,
    pub net_meter_recovery_surcharge_rate: f32,
    pub electric_sect_mod_plan_charge: f32,
    pub electric_sect_mod_plan_charge_rate: f32,
    pub revenue_decoupling_charge: f32,
    pub revenue_decoupling_charge_rate: f32,
    pub distributed_solar_charge: f32,
    pub distributed_solar_charge_rate: f32,
    pub renewable_energy_charge: f32,
    pub renewable_energy_charge_rate: f32,
    pub energy_efficiency_charge: f32,
    pub energy_efficiency_charge_rate: f32,
    pub electric_vehicle_program: f32,
    pub electric_vehicle_program_rate: f32,
    pub provisional_system_plan_factor: f32,
    pub provisional_system_plan_factor_rate: f32,
}

fn field_to_name(field: &str) -> &str {
    match field {
        "generation_service_charge" => "Generation Service Charge",
        "customer_charge" => "Customer Charge",
        "distribution_charge" => "Distribution Charge",
        "transition_charge" => "Transition Charge",
        "transmission_charge" => "Transmission Charge",
        "net_meter_recovery_surcharge" => "Net Meter Recovery Surcharge",
        "electric_sect_mod_plan_charge" => "Electric Sect Mod Plan Charge",
        "revenue_decoupling_charge" => "Revenue Decoupling Charge",
        "distributed_solar_charge" => "Distributed Solar Charge",
        "renewable_energy_charge" => "Renewable Energy Charge",
        "energy_efficiency_charge" => "Energy Efficiency Charge",
        "electric_vehicle_program" => "Electric Vehicle Program",
        "provisional_system_plan_factor" => "Provisional Syst Plan Factor",
        _ => "Unknown Field",
    }
}

pub fn read_pdf(file_path: &str) -> Result<Bill, Box<dyn std::error::Error>> {
    let mut map = HashMap::from([
        ("generation_service_charge", (0, 0.0, 0.0)),
        ("customer_charge", (0, 0.0, 0.0)),
        ("distribution_charge", (0, 0.0, 0.0)),
        ("transition_charge", (0, 0.0, 0.0)),
        ("transmission_charge", (0, 0.0, 0.0)),
        ("net_meter_recovery_surcharge", (0, 0.0, 0.0)),
        ("electric_sect_mod_plan_charge", (0, 0.0, 0.0)),
        ("revenue_decoupling_charge", (0, 0.0, 0.0)),
        ("distributed_solar_charge", (0, 0.0, 0.0)),
        ("renewable_energy_charge", (0, 0.0, 0.0)),
        ("energy_efficiency_charge", (0, 0.0, 0.0)),
        ("electric_vehicle_program", (0, 0.0, 0.0)),
        ("provisional_system_plan_factor", (0, 0.0, 0.0)),
    ]);

    let keys: Vec<&str> = map.keys().copied().collect();
    let result = extract_text_with_positions(file_path).unwrap();

    let mut start_date = Date::ZERO;
    let mut end_date = Date::ZERO;
    let mut total: f32 = 0.0;

    for item in &result {
        debug!("Text: {}, Position: ({}, {})", item.text, item.x, item.y);

        if item.text.contains("Service from") {
            let re = Regex::new(r".*(\d{2}/\d{2}/\d{2})\s+-\s+(\d{2}/\d{2}/\d{2}).*")?;
            match re.captures(item.text.as_str()) {
                Some(caps) => {
                    let s_date = Date::strptime("%m/%d/%y", caps.get(1).unwrap().as_str())?;
                    let e_date = Date::strptime("%m/%d/%y", caps.get(2).unwrap().as_str())?;

                    // Set the dates
                    if start_date == Date::ZERO {
                        start_date = s_date;
                    }
                    if end_date == Date::ZERO {
                        end_date = e_date;
                    }

                    // Check for contiguous dates.
                    if s_date < start_date && e_date.tomorrow()? == start_date {
                        start_date = s_date;
                    } else if e_date > end_date && end_date.tomorrow()? == s_date {
                        end_date = e_date;
                    } else {
                        error!(
                            "Found non-contiguous dates. Start Date: {}, End Date: {}, New Start Date: {}, New End Date: {}",
                            start_date, end_date, s_date, e_date
                        )
                    }
                }
                None => {
                    error!("Could not extract dates from '{}'", item.text)
                }
            }
            info!(
                "Found Service Dates: {} - {} at position ({}, {})",
                start_date, end_date, item.x, item.y
            );
        }

        if item.text.contains("Total Current Charges") {
            for itm in &result {
                if item.y == itm.y && item.x != itm.x {
                    if itm.text.starts_with("$") {
                        let new_total = itm.text[1..].parse::<f32>().unwrap_or(0.0);
                        if total != 0.0 && new_total != total {
                            warn!(
                                "Found multiple totals that don't match! Using {}",
                                new_total
                            );
                        }
                        total = new_total;
                        info!("Found total: {} ", total);
                    } else {
                        warn!("Did not start with $. '{}'", itm.text);
                    }
                }
            }
        }
    }

    let mut total_kwh: i16 = 0;
    for field in keys.iter() {
        if !field.ends_with("rate") {
            //println!("Field: {}", name);
            for item in &result {
                if item.text.contains(field_to_name(field)) {
                    // Find name
                    info!(
                        "Found Field: {} at position ({}, {})",
                        field, item.x, item.y
                    );

                    // Find value and optionally charge
                    let same_row: Vec<&TextItem> = result
                        .iter()
                        .filter(|itm| item.y == itm.y && item.x != itm.x)
                        .collect();
                    if same_row.len() > 2 {
                        warn!(
                            "Warning: More than 2 items found in the same row for field: {}. Skipping",
                            field
                        );
                        continue;
                    }
                    for itm in same_row {
                        if itm.text.starts_with("$") {
                            info!("Found value: {}", itm.text);
                            let val = itm
                                .text
                                .trim_start_matches('$')
                                .replace(",", "")
                                .parse::<f32>()
                                .unwrap_or(0.0);
                            let v = map.get(field).unwrap();
                            map.insert(field, (v.0, v.1, v.2 + val));
                            info!("Setting value to: {}", val);
                        } else if itm.text.contains("kWh") {
                            info!("Found rate: {}", itm.text);
                            let re = Regex::new(r"kWh\s+X").unwrap();
                            let mut split = re.split(&itm.text);
                            let kwh = split.next().unwrap().trim().parse::<i16>().unwrap_or(0);
                            let rate = split.next().unwrap().trim().parse::<f32>().unwrap_or(0.0);
                            let v = map.get(field).unwrap().clone();

                            let rate = (v.0 as f32 * v.1 + kwh as f32 * rate) / (v.0 + kwh) as f32;
                            map.insert(field, (kwh + v.0, rate, v.1));
                            info!("Updating to kWh: {}, rate: {}", kwh + v.0, rate);
                            if kwh > total_kwh {
                                total_kwh = kwh;
                            }
                        }
                    }
                }
            }
        }
    }

    let bill = Bill {
        start_date,
        end_date,
        total,
        kwh: total_kwh,
        generation_service_charge: map["generation_service_charge"].2,
        generation_service_charge_rate: map["generation_service_charge"].1,
        customer_charge: map["customer_charge"].2,
        distribution_charge: map["distribution_charge"].2,
        distribution_charge_rate: map["distribution_charge"].1,
        transition_charge: map["transition_charge"].2,
        transition_charge_rate: map["transition_charge"].1,
        transmission_charge: map["transmission_charge"].2,
        transmission_charge_rate: map["transmission_charge"].1,
        net_meter_recovery_surcharge: map["net_meter_recovery_surcharge"].2,
        net_meter_recovery_surcharge_rate: map["net_meter_recovery_surcharge"].1,
        electric_sect_mod_plan_charge: map["electric_sect_mod_plan_charge"].2,
        electric_sect_mod_plan_charge_rate: map["electric_sect_mod_plan_charge"].1,
        revenue_decoupling_charge: map["revenue_decoupling_charge"].2,
        revenue_decoupling_charge_rate: map["revenue_decoupling_charge"].1,
        distributed_solar_charge: map["distributed_solar_charge"].2,
        distributed_solar_charge_rate: map["distributed_solar_charge"].1,
        renewable_energy_charge: map["renewable_energy_charge"].2,
        renewable_energy_charge_rate: map["renewable_energy_charge"].1,
        energy_efficiency_charge: map["energy_efficiency_charge"].2,
        energy_efficiency_charge_rate: map["energy_efficiency_charge"].1,
        electric_vehicle_program: map["electric_vehicle_program"].2,
        electric_vehicle_program_rate: map["electric_vehicle_program"].1,
        provisional_system_plan_factor: map["provisional_system_plan_factor"].2,
        provisional_system_plan_factor_rate: map["provisional_system_plan_factor"].1,
    };
    Ok(bill)
}

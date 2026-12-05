use std::collections::HashMap;

use pdf_inspector::{TextItem, extract_text_with_positions};
use regex::Regex;
use struct_iterable::Iterable;

pub struct bill {
    generation_service_charge: f32,
    generation_service_charge_rate: f32,
    customer_charge: f32,
    distribution_charge: f32,
    distribution_charge_rate: f32,
    transition_charge: f32,
    transition_charge_rate: f32,
    transmission_charge: f32,
    transmission_charge_rate: f32,
    net_meter_recovery_surcharge: f32,
    net_meter_recovery_surcharge_rate: f32,
    electric_sect_mod_plan_charge: f32,
    electric_sect_mod_plan_charge_rate: f32,
    revenue_decoupling_charge: f32,
    revenue_decoupling_charge_rate: f32,
    distributed_solar_charge: f32,
    distributed_solar_charge_rate: f32,
    renewable_energy_charge: f32,
    renewable_energy_charge_rate: f32,
    energy_efficiency_charge: f32,
    energy_efficiency_charge_rate: f32,
    electric_vehicle_program: f32,
    electric_vehicle_program_rate: f32,
    provisional_system_plan_factor: f32,
    provisional_system_plan_factor_rate: f32,
}

fn field_to_name(field: &str) -> &str {
    match(field) {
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

pub fn read_pdf(file_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut map = HashMap::from([
        ("generation_service_charge", (0.0, 0.0, 0.0)),
        ("customer_charge", (0.0, 0.0, 0.0)),
        ("distribution_charge", (0.0, 0.0, 0.0)),
        ("transition_charge", (0.0, 0.0, 0.0)),
        ("transmission_charge", (0.0, 0.0, 0.0)),
        ("net_meter_recovery_surcharge", (0.0, 0.0, 0.0)),
        ("electric_sect_mod_plan_charge", (0.0, 0.0, 0.0)),
        ("revenue_decoupling_charge", (0.0, 0.0, 0.0)),
        ("distributed_solar_charge", (0.0, 0.0, 0.0)),
        ("renewable_energy_charge", (0.0, 0.0, 0.0)),
        ("energy_efficiency_charge", (0.0, 0.0, 0.0)),
        ("electric_vehicle_program", (0.0, 0.0, 0.0)),
        ("provisional_system_plan_factor", (0.0, 0.0, 0.0))]);
   
    let keys: Vec<&str> = map.keys().copied().collect();
    let result = extract_text_with_positions(file_path).unwrap();
    for field in keys.iter() {
        if ! field.ends_with("rate") {
            //println!("Field: {}", name);
            for item in &result {
                //println!(
                //    "Text: {}, Position: ({}, {})",
                //    item.text, item.x, item.y
                //);

                // Find name
                if item.text.contains(field_to_name(field)) {
                    println!("Found Field: {} at position ({}, {})", field, item.x, item.y);

                    // Find value and optionally charge
                    let same_row : Vec<&TextItem> = result.iter().filter(|itm| item.y == itm.y && item.x != itm.x).collect();
                    if same_row.len() > 2 {
                        println!("Warning: More than 2 items found in the same row for field: {}. Skipping", field);
                        continue
                    }
                    for itm in same_row {
                        if itm.text.starts_with("$") {
                            println!("Found value: {}", itm.text);
                            let val = itm.text.trim_start_matches('$').replace(",", "").parse::<f32>().unwrap_or(0.0);
                            let v = map.get(field).unwrap();
                            map.insert(field, (v.0, v.1, v.2 + val));
                            println!("Setting value to: {}", val);
                        } else if itm.text.contains("kWh") {
                            println!("Found rate: {}", itm.text);
                            let re = Regex::new(r"kWh\s+X").unwrap();
                            let mut split = re.split(&itm.text);
                            let kwh = split.next().unwrap().trim().parse::<f32>().unwrap_or(0.0);
                            let rate = split.next().unwrap().trim().parse::<f32>().unwrap_or(0.0);
                            let v = map.get(field).unwrap().clone();
                            
                            let rate = (v.0 * v.1 + kwh * rate) / (v.0 + kwh);
                            map.insert(field, (kwh + v.0, rate, v.1));
                            println!("Updating to kWh: {}, rate: {}", kwh + v.0, rate);
                        }
                    }
                }
            }
        }
    }
    
    let bill = bill {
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
    Ok(())
}
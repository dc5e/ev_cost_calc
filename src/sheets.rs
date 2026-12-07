extern crate google_sheets4 as sheets4;
extern crate hyper;
extern crate hyper_rustls;

use google_sheets4::api::{
    AppendCellsRequest, BatchUpdateSpreadsheetRequest, CellData, CellFormat, ExtendedValue, NumberFormat, Request, RowData, Table, TextFormat, UpdateTableRequest,
};
use hyper_rustls::HttpsConnector;
use jiff::ZonedDateTime;
use log::{debug, error, info, warn};
use sheets4::Error;
use sheets4::{FieldMask, Sheets, hyper_util, yup_oauth2};
use yup_oauth2::ServiceAccountAuthenticator;

use crate::csv::Usage;
use crate::pdf::Bill;

pub struct SheetsClient<'a> {
    hub: Sheets<HttpsConnector<hyper_util::client::legacy::connect::HttpConnector>>,
    spreadsheet_id: &'a str,
}

impl SheetsClient<'static> {
    pub async fn login() -> Result<SheetsClient<'static>, Error> {
        rustls::crypto::aws_lc_rs::default_provider()
            .install_default()
            .unwrap();

        // Get an ApplicationSecret instance by some means. It contains the `client_id` and
        // `client_secret`, among other things.
        let secret = yup_oauth2::read_service_account_key("serviceaccount.json")
            .await
            .expect("serviceaccount.json");
        // Instantiate the authenticator. It will choose a suitable authentication flow for you,
        // unless you replace  `None` with the desired Flow.
        // Provide your own `AuthenticatorDelegate` to adjust the way it operates and get feedback about
        // what's going on. You probably want to bring in your own `TokenStorage` to persist tokens and
        // retrieve them from storage.
        let connector = hyper_rustls::HttpsConnectorBuilder::new()
            .with_native_roots()
            .unwrap()
            .https_only()
            .enable_http2()
            .build();

        let executor = hyper_util::rt::TokioExecutor::new();

        let auth: yup_oauth2::authenticator::Authenticator<
            HttpsConnector<hyper_util::client::legacy::connect::HttpConnector>,
        > = ServiceAccountAuthenticator::with_client(
            secret,
            yup_oauth2::client::CustomHyperClientBuilder::from(
                hyper_util::client::legacy::Client::builder(executor).build(connector),
            ),
        )
        .persist_tokens_to_disk("tokencache.json")
        .build()
        .await
        .expect("authenticator");

        let client =
            hyper_util::client::legacy::Client::builder(hyper_util::rt::TokioExecutor::new())
                .build(
                    hyper_rustls::HttpsConnectorBuilder::new()
                        .with_native_roots()
                        .unwrap()
                        .https_or_http()
                        .enable_http2()
                        .build(),
                );
        let hub: Sheets<HttpsConnector<hyper_util::client::legacy::connect::HttpConnector>> =
            Sheets::new(client, auth);
        Ok(SheetsClient {
            hub,
            spreadsheet_id: "1ZAvuxbP6gbksJZw1ZsEHlOEOZxROniRtzD0PPPd6s3I",
        })
    }

    pub async fn get_spreadsheet(&self) -> Result<(), Error> {
        let result = self
            .hub
            .spreadsheets()
            .get(self.spreadsheet_id)
            .doit()
            .await;

        match result {
            Err(e) => match e {
                // The Error enum provides details about what exactly happened.
                // You can also just use its `Debug`, `Display` or `Error` traits
                Error::HttpError(_)
                | Error::Io(_)
                | Error::MissingAPIKey
                | Error::MissingToken(_)
                | Error::Cancelled
                | Error::UploadSizeLimitExceeded(_, _)
                | Error::Failure(_)
                | Error::BadRequest(_)
                | Error::FieldClash(_)
                | Error::JsonDecodeError(_, _) => println!("{}", e),
            },
            Ok(res) => println!("Success: {:?}", res),
        }
        Ok(())
    }

    pub async fn check_and_insert(&self, bill: Bill, usage: Usage) {
        let hub = &self.hub;

        // As the method needs a request, you would usually fill it with the desired information
        // into the respective structure. Some of the parts shown here might not be applicable !
        // Values shown here are possibly random and not representative !
        //let mut req = ValueRange::default();

        let result = hub
            .spreadsheets()
            .values_batch_get(self.spreadsheet_id)
            .add_ranges("Charge!A:A")
            .add_ranges("Charge!H:H")
            .doit()
            .await;

        // You can configure optional parameters by calling the respective setters at will, and
        // execute the final call using `doit()`.
        // Values shown here are possibly random and not representative !
        //let result = hub.spreadsheets().values_append(req, "spreadsheetId", "range")
        //            .value_input_option("amet.")
        //            .response_value_render_option("duo")
        //            .response_date_time_render_option("ipsum")
        //            .insert_data_option("gubergren")
        //            .include_values_in_response(true)
        //            .doit().await;

        //match result {
        //    Err(e) => match e {
        //        // The Error enum provides details about what exactly happened.
        //        // You can also just use its `Debug`, `Display` or `Error` traits
        //        Error::HttpError(_)
        //        |Error::Io(_)
        //        |Error::MissingAPIKey
        //        |Error::MissingToken(_)
        //        |Error::Cancelled
        //        |Error::UploadSizeLimitExceeded(_, _)
        //        |Error::Failure(_)
        //        |Error::BadRequest(_)
        //        |Error::FieldClash(_)
        //        |Error::JsonDecodeError(_, _) => println!("{}", e),
        //    },
        //    Ok(res) => {
        //        println!("Success: {:?}", res);
        //        let value_ranges = res.1.value_ranges.unwrap();
        //        println!("{} {}", value_ranges[0].values.as_ref().unwrap().len(), value_ranges[1].values.as_ref().unwrap().len());
        //    }
        //}

        let res = result.expect("Failed to get values from Google Sheets");
        let value_ranges = res.1.value_ranges.unwrap();
        debug!(
            "{} {}",
            value_ranges[0].values.as_ref().unwrap().len(),
            value_ranges[1].values.as_ref().unwrap().len()
        );

        let date_string = format!(
            "{} - {}",
            bill.start_date.strftime("%-m/%-d/%y"),
            bill.end_date.strftime("%-m/%-d/%y")
        );
        info!("Working on Date: {}", date_string);

        // Check that the date_string doesn't exist already in the table
        for r in value_ranges[1].values.as_ref().unwrap() {
            for cell in r {
                match cell.as_str() {
                    Some(s) => {
                        if s == &date_string {
                            error!("Found matching date range: {}. Not continuing.", s);
                            return;
                        }
                    }
                    None => {}
                };
            }
        }

        self.update_calculator(&bill, &usage, &date_string).await;
        self.update_charge(&bill, &usage, &date_string).await;
    }

    pub async fn update_calculator(&self, bill: &Bill, usage: &Usage, date_string: &String) {
        // Build out the values to insert into the sheet
        let req = BatchUpdateSpreadsheetRequest {
            requests: Some(vec![Request {
                append_cells: Some(AppendCellsRequest {
                    fields: Some(FieldMask::new(["*"].as_ref())),
                    rows: Some(vec![RowData {
                        values: Some(vec![
                            CellData {
                                // Date
                                user_entered_value: Some(ExtendedValue {
                                    string_value: Some(date_string.clone()),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // kWh
                                user_entered_value: Some(ExtendedValue {
                                    number_value: Some(bill.kwh as f64),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // Customer Charge
                                user_entered_value: Some(ExtendedValue {
                                    number_value: Some(bill.customer_charge as f64),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // Bill Total
                                user_entered_value: Some(ExtendedValue {
                                    number_value: Some(bill.total as f64),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // EV Usage
                                user_entered_format: Some(CellFormat {
                                    text_format: Some(TextFormat {
                                        bold: Some(true),
                                        ..TextFormat::default()
                                    }),
                                    ..CellFormat::default()
                                }),
                                user_entered_value: Some(ExtendedValue {
                                    number_value: Some(usage.ev_usage as f64),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // Emporia Usage
                                user_entered_value: Some(ExtendedValue {
                                    number_value: Some(usage.emporia_usage as f64),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // Solar Generation
                                user_entered_value: Some(ExtendedValue {
                                    number_value: Some(usage.solar_generation as f64),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // EV % of electricity
                                user_entered_format: Some(CellFormat {
                                    number_format: Some(NumberFormat {
                                        pattern: None,
                                        type_: Some(String::from("PERCENT")),
                                    }),
                                    ..CellFormat::default()
                                }),
                                user_entered_value: Some(ExtendedValue {
                                    formula_value: Some(String::from("=E:E/(F:F+G:G)")),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // Total
                                user_entered_format: Some(CellFormat {
                                    text_format: Some(TextFormat {
                                        bold: Some(true),
                                        ..TextFormat::default()
                                    }),
                                    ..CellFormat::default()
                                }),
                                user_entered_value: Some(ExtendedValue {
                                    formula_value: Some(String::from("=E:E*W:W + C:C * H:H")),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData::default(), // Blank
                            CellData {
                                // Generation Service Charge
                                user_entered_value: Some(ExtendedValue {
                                    number_value: Some(bill.generation_service_charge_rate as f64),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // Distribution 
                                user_entered_value: Some(ExtendedValue {
                                    number_value: Some(bill.distribution_charge_rate as f64),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // Transition
                                user_entered_value: Some(ExtendedValue {
                                    number_value: Some(bill.transition_charge_rate as f64),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // Transmission
                                user_entered_value: Some(ExtendedValue {
                                    number_value: Some(bill.transmission_charge_rate as f64),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // Net Meter Recovery
                                user_entered_value: Some(ExtendedValue {
                                    number_value: Some(bill.net_meter_recovery_surcharge_rate as f64),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // Electric Sec Mod Plan Charge
                                user_entered_value: Some(ExtendedValue {
                                    number_value: Some(bill.electric_sect_mod_plan_charge_rate as f64),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // Revenue Decoupling
                                user_entered_value: Some(ExtendedValue {
                                    number_value: Some(bill.revenue_decoupling_charge_rate as f64),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // Distributed Solar
                                user_entered_value: Some(ExtendedValue {
                                    number_value: Some(bill.distributed_solar_charge_rate as f64),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // Renewable
                                user_entered_value: Some(ExtendedValue {
                                    number_value: Some(bill.renewable_energy_charge_rate as f64),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // Energy Efficiency
                                user_entered_value: Some(ExtendedValue {
                                    number_value: Some(bill.energy_efficiency_charge_rate as f64),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // Electric Vehicle Program
                                user_entered_value: Some(ExtendedValue {
                                    number_value: Some(bill.electric_vehicle_program_rate as f64),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // Provisional Syst Plan Factor
                                user_entered_value: Some(ExtendedValue {
                                    number_value: Some(bill.provisional_system_plan_factor_rate as f64),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                        ]),
                    }]),
                    sheet_id: Some(1019253995),
                    table_id: Some(String::from("1284513628")),
                }),
                ..Request::default()
            }]),
            ..BatchUpdateSpreadsheetRequest::default()
        };

        let result = self.hub
            .spreadsheets()
            .batch_update(req, self.spreadsheet_id)
            .doit()
            .await;

        match result {
            Err(e) => match e {
                // The Error enum provides details about what exactly happened.
                // You can also just use its `Debug`, `Display` or `Error` traits
                Error::HttpError(_)
                | Error::Io(_)
                | Error::MissingAPIKey
                | Error::MissingToken(_)
                | Error::Cancelled
                | Error::UploadSizeLimitExceeded(_, _)
                | Error::Failure(_)
                | Error::BadRequest(_)
                | Error::FieldClash(_)
                | Error::JsonDecodeError(_, _) => println!("{}", e),
            },
            Ok(res) => println!("Success: {:?}", res),
        }
    }

    pub async fn update_charge(&self, bill: &Bill, usage: &Usage, date_string: &String) {
        let today = ZonedDateTime::now().date();
        // Build out the values to insert into the sheet
        let req = BatchUpdateSpreadsheetRequest {
            requests: Some(vec![Request {
                append_cells: Some(AppendCellsRequest {
                    fields: Some(FieldMask::new(["*"].as_ref())),
                    rows: Some(vec![RowData {
                        values: Some(vec![
                            CellData {
                                // Date
                                user_entered_value: Some(ExtendedValue {
                                    string_value: Some(today.strftime("%-m/%-d/%y").to_string()),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // kWh
                                user_entered_value: Some(ExtendedValue {
                                    number_value: Some(usage.ev_usage as f64),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData::default(),
                            CellData {
                                // Bill Total
                                user_entered_format: Some(CellFormat {
                                    text_format: Some(TextFormat {
                                        bold: Some(true),
                                        ..TextFormat::default()
                                    }),
                                    ..CellFormat::default()
                                }),
                                user_entered_value: Some(ExtendedValue {
                                    number_value: Some( 
                                        ((((bill.total - bill.customer_charge) / bill.kwh as f32) * usage.ev_usage) + 
                                        (bill.customer_charge * (usage.ev_usage / (usage.emporia_usage + usage.solar_generation)))).into()
                                    ),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // Rate
                                user_entered_format: Some(CellFormat {
                                    horizontal_alignment: Some(String::from("CENTER")),
                                    ..CellFormat::default()
                                }),
                                user_entered_value: Some(ExtendedValue {
                                    formula_value: Some(String::from("=D:D/B:B")),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // EV GO Credit
                                user_entered_value: Some(ExtendedValue {
                                    string_value: Some(String::from("No")),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // Location
                                user_entered_value: Some(ExtendedValue {
                                    string_value: Some(String::from("Home")),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                            CellData {
                                // Comments
                                user_entered_value: Some(ExtendedValue {
                                    string_value: Some(date_string.clone()),
                                    ..ExtendedValue::default()
                                }),
                                ..CellData::default()
                            },
                        ]),
                    }]),
                    sheet_id: Some(70619266),
                    table_id: Some(String::from("923453783")),
                }),
                ..Request::default()
            }]),
            ..BatchUpdateSpreadsheetRequest::default()
        };

        let result = self.hub
            .spreadsheets()
            .batch_update(req, self.spreadsheet_id)
            .doit()
            .await;

        match result {
            Err(e) => match e {
                // The Error enum provides details about what exactly happened.
                // You can also just use its `Debug`, `Display` or `Error` traits
                Error::HttpError(_)
                | Error::Io(_)
                | Error::MissingAPIKey
                | Error::MissingToken(_)
                | Error::Cancelled
                | Error::UploadSizeLimitExceeded(_, _)
                | Error::Failure(_)
                | Error::BadRequest(_)
                | Error::FieldClash(_)
                | Error::JsonDecodeError(_, _) => println!("{}", e),
            },
            Ok(res) => println!("Success: {:?}", res),
        }
    }
}
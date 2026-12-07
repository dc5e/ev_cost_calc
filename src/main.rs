use crate::{csv::read_csv, pdf::read_pdf, sheets::SheetsClient};
use env_logger::Env;
use log::info;

pub mod csv;
pub mod pdf;
pub mod sheets;

#[tokio::main]
async fn main() {
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();

    let bill = read_pdf("document-0.pdf").expect("Failed to read PDF file");
    info!("{:?}", bill);

    let usage = read_csv("FCAE74-Vue-1DAY.csv", bill.start_date, bill.end_date)
        .expect("Failed to read CSV file");
    info!("{:?}", usage);

    let sheets_client = SheetsClient::login()
        .await
        .expect("Failed to login to Google Sheets");
    //sheets_client.get_spreadsheet().await.expect("Failed to get spreadsheet");
    sheets_client.check_and_insert(bill, usage).await;
}

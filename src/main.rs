use env_logger::Env;
use ev_cost_calc::pdf::read_pdf;
use log::info;

fn main() {
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();

    let bill = read_pdf("document-01.pdf").expect("Failed to read PDF file");
    info!("{:?}", bill);
}

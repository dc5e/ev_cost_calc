use ev_cost_calc::pdf::read_pdf;

fn main() {
    println!("Hello, world!");

    read_pdf("document-01.pdf").expect("Failed to read PDF file");
}

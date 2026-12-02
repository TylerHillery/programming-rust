use fern_sim::Fern;

fn main() {
    let mut fern = Fern {
        size: 1.0,
        growth_rate: 0.001,
    };
    fern_sim::run_simulation(&mut fern, 1000);
    println!("final fern size: {}", fern.size);
}

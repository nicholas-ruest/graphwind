fn main() {
    println!("{}", gw_benchmark::json());
    if !gw_benchmark::evaluate().passed {
        std::process::exit(1);
    }
}

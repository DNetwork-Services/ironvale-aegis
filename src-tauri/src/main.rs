#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 3 && args[1] == "--guard" {
        if let Err(e) = ironvale_aegis::run_guard(&args[2]) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    ironvale_aegis::run()
}

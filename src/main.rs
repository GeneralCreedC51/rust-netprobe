mod args;
mod probe;
mod report;

use std::env;
use std::process;

use args::Config;

fn main() {
    let config = match Config::parse(env::args().skip(1)) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("error: {error}\n");
            eprintln!("{}", Config::usage());
            process::exit(2);
        }
    };

    if config.help {
        println!("{}", Config::usage());
        return;
    }

    let results = probe::probe_all(&config.hosts, &config.ports, config.timeout);

    if config.json {
        println!("{}", report::render_json(&results));
    } else {
        println!("{}", report::render_table(&results));
    }

    if !results.iter().all(probe::ProbeResult::is_open) {
        process::exit(1);
    }
}

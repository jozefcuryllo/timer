use std::env;
use std::io::{self, Write};
use std::thread::sleep;
use std::time::{Duration, Instant};

fn parse_start_time(arg: &str) -> u64 {
    // Try HH:MM:SS
    if let Some((h, m, s)) = arg.split_once(':').and_then(|(h, rest)| {
        rest.split_once(':').map(|(m, s)| (h, m, s))
    }) {
        let h: u64 = h.parse().unwrap_or(0);
        let m: u64 = m.parse().unwrap_or(0);
        let s: u64 = s.parse().unwrap_or(0);
        return h * 3600 + m * 60 + s;
    }

    // Otherwise, assume it's total seconds
    arg.parse::<u64>().unwrap_or(0)
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let start_offset_secs = if args.len() > 1 {
        parse_start_time(&args[1])
    } else {
        0
    };

    let start_instant = Instant::now();
    println!("Timer starting from {} seconds (Ctrl+C to stop)\n", start_offset_secs);

    let mut out = io::stdout();

    loop {
        let elapsed = start_instant.elapsed().as_secs();
        let total = start_offset_secs + elapsed;

        let hours = total / 3600;
        let minutes = (total % 3600) / 60;
        let seconds = total % 60;

        print!("\r{:02}:{:02}:{:02}", hours, minutes, seconds);
        out.flush().expect("flush failed");

        sleep(Duration::from_millis(250));
    }
}
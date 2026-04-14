use std::io::Write;

mod calculator;

fn main() {
    println!("MethCalc :)");

    loop {
        print!("> ");
        std::io::stdout()
            .flush()
            .expect("Unable to write to console");

        let mut line = String::new();
        match std::io::stdin().read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) => {
                eprintln!("error: failed to read input: {error}");
                break;
            }
        }

        let trimmed = line.trim();
        if trimmed == "q" {
            break;
        }
        if trimmed.is_empty() {
            continue;
        }

        match calculator::calculate(trimmed) {
            Ok(result) => println!("{}", result),
            Err(error) => eprintln!("error: {error}"),
        }
    }
}

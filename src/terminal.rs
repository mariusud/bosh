

use std::io::Write;

const BOLD_CYAN: &str = "\x1b[1;36m";
const BOLD_GREEN: &str = "\x1b[1;32m";
const WELCOME_MESSAGE_COLOR: &str = "\x1b[1;36m";
const RESET: &str = "\x1b[0m";

pub fn welcome_message() {
    println!("{WELCOME_MESSAGE_COLOR}Welcome to BOSH!{RESET}");
    println!("{WELCOME_MESSAGE_COLOR}Ask me anything, and I'll do my best to answer.{RESET}");
}

pub fn get_input() -> String {
    std::io::stdout().flush().expect("Failed to flush stdout");

    print!("{}", "─".repeat(60));       
    println!();
    print!("\n{}", "─".repeat(60));       
    
    print!("\x1b[1A\r{BOLD_CYAN}❯{RESET} ");
    std::io::stdout().flush().expect("Failed to flush stdout");

    let mut response = String::new();
    std::io::stdin()
        .read_line(&mut response)
        .expect("Failed to get input");
    
    println!();   // skip past the already-drawn rule line
    response.trim_end().to_string()
}

pub fn write_output(output: &str) {
    println!("\n{BOLD_GREEN}bosh{RESET} {output}");
}
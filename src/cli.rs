use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::start_server;

/* Helper */
fn is_port_in_use(port: u16) -> bool {
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    TcpStream::connect_timeout(&address, Duration::from_secs(1)).is_ok()
}

/* Main */
static SHELL_RUNNING: AtomicBool = AtomicBool::new(false);

pub fn parse_cli(command: &[String]) -> Result<(), String> {
    if command.is_empty() {
        return Ok(());
    }

    match command[0].as_str() {
        "-h" | "--help" => print_help(),
        "shell" => {
            if SHELL_RUNNING.load(Ordering::SeqCst) {
                return Err("instance of shell already running".to_string());
            }

            run_shell();
            SHELL_RUNNING.store(true, Ordering::SeqCst);
        }
        "start" => {
            if is_port_in_use(8080) {
                println!("Server could not be started, something already running in port 8080");
                return Ok(());
            }
            return start_server();
        }
        other => {
            println!("Unknown Command: {}", other);
            println!("Run --help, -h for more info.");
        }
    }

    Ok(())
}

fn print_help() {
    println!("Usage: ushort start | ushort <commands>");
    println!("\nCommands: ");
    println!("  {:<20}\tStart localhost server at port 8080.", "start");
    println!("  {:<20}\tStart an instance of shell.", "shell");
    println!("  {:<20}\tDisplay this output.", "-h, --help");
}

fn run_shell() {
    // TODO: implement interactive shell
    println!("shell not implemented yet");
}

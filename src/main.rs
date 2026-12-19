mod commands;
mod schedule;
mod secret;
mod store;

use std::process::ExitCode;

use clap::{Parser, Subcommand};
use inquire::InquireError;
use jiff::ZonedDateTime;

use crate::store::State;

#[derive(Parser)]
#[command(version, about = "Practice passwords with spaced repetition")]
struct Cli {
	#[command(subcommand)]
	command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
	#[command(about = "Practice every password that is due (default)")]
	Drill,
	#[command(about = "Add a password to practice")]
	Create,
	#[command(about = "Show passwords and when they are due")]
	List,
	#[command(about = "Print the passwords due today, nothing when none")]
	Due,
	#[command(about = "Stop practicing a password")]
	Remove { label: String },
}

fn main() -> ExitCode {
	match run(Cli::parse()) {
		Ok(()) => ExitCode::SUCCESS,
		Err(error)
			if matches!(error.downcast_ref(), Some(InquireError::OperationCanceled | InquireError::OperationInterrupted)) =>
		{
			ExitCode::SUCCESS
		},
		Err(error) => {
			eprintln!("error: {error:#}");
			ExitCode::FAILURE
		},
	}
}

fn run(cli: Cli) -> anyhow::Result<()> {
	let today = ZonedDateTime::now().date();
	let mut state = State::load()?;
	match cli.command.unwrap_or(Command::Drill) {
		Command::Drill => commands::drill(&mut state, today),
		Command::Create => commands::create(&mut state, today),
		Command::List => commands::list(&state, today),
		Command::Due => {
			commands::due(&state, today);
			Ok(())
		},
		Command::Remove { label } => commands::remove(&mut state, &label),
	}
}

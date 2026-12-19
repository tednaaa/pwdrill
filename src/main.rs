mod commands;
mod schedule;
mod secret;
mod store;
mod ui;
mod watch;

use std::io::{self, Write as _};
use std::process::ExitCode;

use clap::{CommandFactory as _, Parser, Subcommand};
use clap_complete::Shell;
use jiff::ZonedDateTime;

use crate::store::State;
use crate::ui::{Canceled, Dialog, Terminal, Ui};
use crate::watch::Format;

#[derive(Parser)]
#[command(version, about = "Practice passwords with spaced repetition")]
struct Cli {
	#[arg(long, value_name = "SHELL", help = "Print a completion script for the given shell to stdout")]
	completions: Option<Shell>,

	#[command(subcommand)]
	command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
	#[command(about = "Practice every password that is due (default)")]
	Drill {
		#[arg(long, help = "Wait for Enter before exiting, for a terminal window opened just for the practice")]
		wait: bool,
		#[arg(long, conflicts_with = "wait", help = "Ask in macOS dialogs instead of the terminal")]
		dialog: bool,
	},
	#[command(about = "Add a password to practice")]
	Create {
		#[arg(long, help = "Ask in macOS dialogs instead of the terminal")]
		dialog: bool,
	},
	#[command(about = "Show passwords and when they are due")]
	List,
	#[command(about = "Print the passwords due today, nothing when none")]
	Due,
	#[command(about = "Stop practicing a password")]
	Remove { label: String },
	#[command(about = "Keep printing the due passwords for a status bar, a line per change")]
	Watch {
		#[arg(long, value_enum)]
		format: Format,
	},
}

fn main() -> ExitCode {
	let cli = Cli::parse();
	let wait = matches!(cli.command, Some(Command::Drill { wait: true, .. }));
	let dialog = matches!(cli.command, Some(Command::Drill { dialog: true, .. } | Command::Create { dialog: true }));

	let code = match run(cli) {
		Ok(()) => ExitCode::SUCCESS,
		Err(error) if error.is::<Canceled>() => return ExitCode::SUCCESS,
		Err(error) if dialog => {
			if Dialog::alert(&format!("{error:#}")).is_err() {
				eprintln!("error: {error:#}");
			}
			ExitCode::FAILURE
		},
		Err(error) => {
			eprintln!("error: {error:#}");
			ExitCode::FAILURE
		},
	};

	if wait && wait_for_enter().is_err() {
		return ExitCode::FAILURE;
	}
	code
}

fn wait_for_enter() -> io::Result<()> {
	print!("\nPress Enter to close");
	io::stdout().flush()?;
	io::stdin().read_line(&mut String::new())?;
	Ok(())
}

fn run(cli: Cli) -> anyhow::Result<()> {
	if let Some(shell) = cli.completions {
		let mut command = Cli::command();
		let name = command.get_name().to_owned();
		clap_complete::generate(shell, &mut command, name, &mut io::stdout());
		return Ok(());
	}

	let command = cli.command.unwrap_or(Command::Drill { wait: false, dialog: false });
	if let Command::Watch { format } = command {
		return watch::watch(format);
	}

	let _lock = matches!(command, Command::Drill { .. } | Command::Create { .. }).then(store::lock).transpose()?;
	let today = ZonedDateTime::now().date();
	let mut state = State::load()?;
	match command {
		Command::Drill { dialog, .. } => commands::drill(ui(dialog).as_mut(), &mut state, today),
		Command::Create { dialog } => commands::create(ui(dialog).as_mut(), &mut state, today),
		Command::List => commands::list(&state, today),
		Command::Due => {
			commands::due(&state, today);
			Ok(())
		},
		Command::Remove { label } => commands::remove(&mut state, &label),
		Command::Watch { .. } => Ok(()),
	}
}

fn ui(dialog: bool) -> Box<dyn Ui> {
	if dialog { Box::new(Dialog::default()) } else { Box::new(Terminal) }
}

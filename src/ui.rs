use std::{error::Error, fmt, mem, process::Command};

use anyhow::{Context as _, bail};
use inquire::{InquireError, Password, PasswordDisplayMode, Text};

const DIALOG_TITLE: &str = "pwdrill";
const USER_CANCELED: &str = "(-128)";

pub(crate) trait Ui {
	fn text(&mut self, prompt: &str) -> anyhow::Result<String>;
	fn secret(&mut self, prompt: &str) -> anyhow::Result<String>;
	fn say(&mut self, message: &str);
	fn finish(&mut self) -> anyhow::Result<()>;
}

#[derive(Debug)]
pub(crate) struct Canceled;

impl fmt::Display for Canceled {
	fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		formatter.write_str("canceled")
	}
}

impl Error for Canceled {}

pub(crate) fn from_inquire(error: InquireError) -> anyhow::Error {
	match error {
		InquireError::OperationCanceled | InquireError::OperationInterrupted => Canceled.into(),
		error => error.into(),
	}
}

pub(crate) struct Terminal;

impl Ui for Terminal {
	fn text(&mut self, prompt: &str) -> anyhow::Result<String> {
		Text::new(prompt).prompt().map_err(from_inquire)
	}

	fn secret(&mut self, prompt: &str) -> anyhow::Result<String> {
		Password::new(prompt)
			.with_display_mode(PasswordDisplayMode::Masked)
			.without_confirmation()
			.prompt()
			.map_err(from_inquire)
	}

	fn say(&mut self, message: &str) {
		println!("{message}");
	}

	fn finish(&mut self) -> anyhow::Result<()> {
		Ok(())
	}
}

#[derive(Default)]
pub(crate) struct Dialog {
	notes: Vec<String>,
}

impl Dialog {
	pub(crate) fn alert(message: &str) -> anyhow::Result<()> {
		osascript(
			&format!(r#"display dialog (item 1 of argv) with title "{DIALOG_TITLE}" buttons {{"OK"}} default button "OK""#),
			message,
		)
		.map(drop)
	}

	fn ask(&mut self, prompt: &str, hidden: bool) -> anyhow::Result<String> {
		let message = match mem::take(&mut self.notes) {
			notes if notes.is_empty() => prompt.to_owned(),
			notes => format!("{}\n\n{prompt}", notes.join("\n")),
		};
		let hidden = if hidden { " with hidden answer" } else { "" };
		osascript(
			&format!(
				r#"return text returned of (display dialog (item 1 of argv) with title "{DIALOG_TITLE}" default answer ""{hidden})"#
			),
			&message,
		)
	}
}

impl Ui for Dialog {
	fn text(&mut self, prompt: &str) -> anyhow::Result<String> {
		self.ask(prompt, false)
	}

	fn secret(&mut self, prompt: &str) -> anyhow::Result<String> {
		self.ask(prompt, true)
	}

	fn say(&mut self, message: &str) {
		self.notes.push(message.to_owned());
	}

	fn finish(&mut self) -> anyhow::Result<()> {
		match mem::take(&mut self.notes) {
			notes if notes.is_empty() => Ok(()),
			notes => Self::alert(&notes.join("\n")),
		}
	}
}

fn osascript(statement: &str, message: &str) -> anyhow::Result<String> {
	let output = Command::new("osascript")
		.args(["-e", "on run argv", "-e", "activate", "-e", statement, "-e", "end run", message])
		.output()
		.context("running osascript")?;
	if output.status.success() {
		let mut answer = String::from_utf8(output.stdout).context("reading the dialog answer")?;
		if answer.ends_with('\n') {
			answer.pop();
		}
		return Ok(answer);
	}

	let error = String::from_utf8_lossy(&output.stderr);
	if error.contains(USER_CANCELED) {
		return Err(Canceled.into());
	}
	bail!("osascript: {}", error.trim())
}

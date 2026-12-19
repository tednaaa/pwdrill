use std::{
	fs,
	sync::mpsc::{self, RecvTimeoutError},
	time::Duration,
};

use anyhow::{Context as _, bail};
use clap::ValueEnum;
use jiff::ZonedDateTime;
use notify::{RecursiveMode, Watcher as _};
use serde_json::json;

use crate::store::{self, State};

const DATE_RECHECK: Duration = Duration::from_hours(1);

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum Format {
	Waybar,
}

pub(crate) fn watch(format: Format) -> anyhow::Result<()> {
	let path = store::path()?;
	let directory = path.parent().context("the state file has no parent directory")?;
	fs::create_dir_all(directory).with_context(|| format!("creating {}", directory.display()))?;

	let (sender, receiver) = mpsc::channel();
	let mut watcher = notify::recommended_watcher(sender)?;
	watcher.watch(directory, RecursiveMode::NonRecursive)?;

	let mut shown = None;
	loop {
		let line = match State::load() {
			Ok(state) => render(format, &state.due_labels(ZonedDateTime::now().date())),
			Err(error) => render_error(format, &error),
		};
		if shown.as_ref() != Some(&line) {
			println!("{line}");
			shown = Some(line);
		}

		match receiver.recv_timeout(DATE_RECHECK) {
			Ok(_) | Err(RecvTimeoutError::Timeout) => {},
			Err(RecvTimeoutError::Disconnected) => bail!("stopped watching {}", directory.display()),
		}
	}
}

fn render(format: Format, due: &[&str]) -> String {
	match format {
		Format::Waybar => {
			let text = if due.is_empty() { String::new() } else { due.len().to_string() };
			json!({ "text": text, "tooltip": due.join("\n") }).to_string()
		},
	}
}

fn render_error(format: Format, error: &anyhow::Error) -> String {
	match format {
		Format::Waybar => json!({ "text": "!", "tooltip": format!("{error:#}"), "class": "error" }).to_string(),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn waybar_shows_the_due_count_with_labels_in_the_tooltip() {
		assert_eq!(render(Format::Waybar, &["bitwarden", "mail"]), r#"{"text":"2","tooltip":"bitwarden\nmail"}"#);
	}

	#[test]
	fn waybar_text_is_empty_when_nothing_is_due() {
		assert_eq!(render(Format::Waybar, &[]), r#"{"text":"","tooltip":""}"#);
	}
}

use std::{
	env, fs,
	path::{Path, PathBuf},
	sync::mpsc::{self, RecvTimeoutError, Sender},
	time::Duration,
};

use anyhow::{Context as _, bail};
use clap::ValueEnum;
use jiff::ZonedDateTime;
use notify::{Event, EventKindMask, RecommendedWatcher, RecursiveMode, Watcher as _};
use serde_json::json;

use crate::store::{self, State};

const MAX_DATE_RECHECK: Duration = Duration::from_hours(1);
const SWIFTBAR_RESET: &str = "~~~";

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum Format {
	Waybar,
	Swiftbar,
}

pub(crate) fn watch(format: Format) -> anyhow::Result<()> {
	let path = store::path()?;
	let directory = path.parent().context("the state file has no parent directory")?;
	fs::create_dir_all(directory).with_context(|| format!("creating {}", directory.display()))?;
	let executable = executable()?;

	let (sender, receiver) = mpsc::channel();
	let _watcher = watcher(sender, directory)?;

	let mut shown = None;
	loop {
		let output = match State::load() {
			Ok(state) => render(format, &state.due_labels(ZonedDateTime::now().date()), &executable),
			Err(error) => render_error(format, &error),
		};
		if shown.as_ref() != Some(&output) {
			println!("{output}");
			shown = Some(output);
		}

		match receiver.recv_timeout(date_recheck(&ZonedDateTime::now())) {
			Ok(_) | Err(RecvTimeoutError::Timeout) => receiver.try_iter().for_each(drop),
			Err(RecvTimeoutError::Disconnected) => bail!("stopped watching {}", directory.display()),
		}
	}
}

fn date_recheck(now: &ZonedDateTime) -> Duration {
	now
		.tomorrow()
		.and_then(|tomorrow| tomorrow.start_of_day())
		.ok()
		.and_then(|midnight| Duration::try_from(now.duration_until(&midnight)).ok())
		.map_or(MAX_DATE_RECHECK, |until_midnight| until_midnight.min(MAX_DATE_RECHECK))
}

fn watcher(sender: Sender<notify::Result<Event>>, directory: &Path) -> notify::Result<RecommendedWatcher> {
	let config = notify::Config::default().with_event_kinds(EventKindMask::CORE);
	let mut watcher = RecommendedWatcher::new(sender, config)?;
	watcher.watch(directory, RecursiveMode::NonRecursive)?;
	Ok(watcher)
}

fn executable() -> anyhow::Result<String> {
	let path = match env::args_os().next().map(PathBuf::from) {
		Some(path) if path.is_absolute() => path,
		_ => env::current_exe().context("finding the pwdrill executable")?,
	};
	path.into_os_string().into_string().map_err(|path| anyhow::anyhow!("non-UTF-8 executable path {}", path.display()))
}

fn render(format: Format, due: &[&str], executable: &str) -> String {
	match format {
		Format::Waybar => {
			let text = if due.is_empty() { String::new() } else { due.len().to_string() };
			json!({ "text": text, "tooltip": due.join("\n") }).to_string()
		},
		Format::Swiftbar => {
			let action = |title: &str, command: &str| {
				format!(r#"{title} | bash="{executable}" param0={command} param1=--dialog terminal=false"#)
			};
			let mut lines = vec![SWIFTBAR_RESET.to_owned()];
			if due.is_empty() {
				lines.extend(["🔑".to_owned(), "---".to_owned(), "Nothing to practice today".to_owned()]);
			} else {
				lines.extend([format!("🔑 {}", due.len()), "---".to_owned()]);
				lines.extend(due.iter().map(|label| (*label).to_owned()));
				lines.extend(["---".to_owned(), action("Practice now", "drill")]);
			}
			lines.push(action("Add password", "create"));
			lines.join("\n")
		},
	}
}

fn render_error(format: Format, error: &anyhow::Error) -> String {
	let message = format!("{error:#}");
	match format {
		Format::Waybar => json!({ "text": "!", "tooltip": message, "class": "error" }).to_string(),
		Format::Swiftbar => [SWIFTBAR_RESET, "🔑 !", "---", &message.replace('\n', " ")].join("\n"),
	}
}

#[cfg(test)]
mod tests {
	use jiff::{civil::date, tz::TimeZone};

	use super::*;

	const EXECUTABLE: &str = "/usr/bin/pwdrill";

	#[test]
	fn date_is_rechecked_at_midnight_when_it_is_less_than_an_hour_away() -> anyhow::Result<()> {
		let now = date(2026, 12, 20).at(23, 40, 0, 0).to_zoned_datetime(TimeZone::UTC)?;
		assert_eq!(date_recheck(&now), Duration::from_mins(20));
		Ok(())
	}

	#[test]
	fn date_is_rechecked_within_an_hour_during_the_day() -> anyhow::Result<()> {
		let now = date(2026, 12, 20).at(10, 0, 0, 0).to_zoned_datetime(TimeZone::UTC)?;
		assert_eq!(date_recheck(&now), MAX_DATE_RECHECK);
		Ok(())
	}

	#[test]
	fn reading_the_state_file_does_not_wake_the_watcher() -> anyhow::Result<()> {
		let directory = env::temp_dir().join(format!("pwdrill-watch-{}", std::process::id()));
		fs::create_dir_all(&directory)?;
		let file = directory.join("state.json");
		fs::write(&file, "{}")?;
		let (sender, receiver) = mpsc::channel();
		let _watcher = watcher(sender, &directory)?;

		fs::read_to_string(&file)?;
		let woke = receiver.recv_timeout(Duration::from_millis(200)).is_ok();

		fs::remove_dir_all(&directory)?;
		assert!(!woke);
		Ok(())
	}

	#[test]
	fn waybar_shows_the_due_count_with_labels_in_the_tooltip() {
		assert_eq!(
			render(Format::Waybar, &["bitwarden", "mail"], EXECUTABLE),
			r#"{"text":"2","tooltip":"bitwarden\nmail"}"#
		);
	}

	#[test]
	fn waybar_text_is_empty_when_nothing_is_due() {
		assert_eq!(render(Format::Waybar, &[], EXECUTABLE), r#"{"text":"","tooltip":""}"#);
	}

	#[test]
	fn swiftbar_lists_the_due_labels_and_offers_practice() {
		assert_eq!(
			render(Format::Swiftbar, &["bitwarden", "mail"], EXECUTABLE),
			[
				"~~~",
				"🔑 2",
				"---",
				"bitwarden",
				"mail",
				"---",
				r#"Practice now | bash="/usr/bin/pwdrill" param0=drill param1=--dialog terminal=false"#,
				r#"Add password | bash="/usr/bin/pwdrill" param0=create param1=--dialog terminal=false"#,
			]
			.join("\n")
		);
	}

	#[test]
	fn swiftbar_offers_only_adding_when_nothing_is_due() {
		assert_eq!(
			render(Format::Swiftbar, &[], EXECUTABLE),
			[
				"~~~",
				"🔑",
				"---",
				"Nothing to practice today",
				r#"Add password | bash="/usr/bin/pwdrill" param0=create param1=--dialog terminal=false"#,
			]
			.join("\n")
		);
	}
}

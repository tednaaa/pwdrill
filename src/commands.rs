use anyhow::bail;
use inquire::Confirm;
use jiff::civil::Date;

use crate::{
	schedule::{self, Outcome},
	secret,
	store::{Entry, State},
	ui::{self, Ui},
};

const REPEATS_AFTER_CREATE: usize = 3;
const REPEATS_AFTER_FORGET: usize = 2;

struct Answer {
	login: Option<String>,
	password: String,
}

struct Check {
	login: Option<bool>,
	password: bool,
}

impl Check {
	fn passed(&self) -> bool {
		self.login.unwrap_or(true) && self.password
	}

	fn summary(&self) -> String {
		let mark = |correct: bool| if correct { "✓" } else { "✗" };
		match self.login {
			Some(login) => format!("{} login  {} password", mark(login), mark(self.password)),
			None => format!("{} password", mark(self.password)),
		}
	}
}

pub(crate) fn create(ui: &mut dyn Ui, state: &mut State, today: Date) -> anyhow::Result<()> {
	let label = loop {
		let label = ui.text("Label:")?.trim().to_owned();
		if label.is_empty() {
			ui.say("Label is required");
		} else if state.entries.iter().any(|entry| entry.label == label) {
			ui.say("Label already exists");
		} else {
			break label;
		}
	};
	let login = Some(ui.text("Login, leave empty to practice the password only:")?).filter(|login| !login.is_empty());
	let password = loop {
		let password = ui.secret("Password:")?;
		if password.is_empty() {
			ui.say("Password is required");
		} else if ui.secret("Password again:")? == password {
			break password;
		} else {
			ui.say("Passwords don't match");
		}
	};

	ui.say(&format!("Type it {REPEATS_AFTER_CREATE} times in a row"));
	repeat(ui, &label, login.is_some(), REPEATS_AFTER_CREATE, |answer| Check {
		login: login.as_ref().map(|login| answer.login.as_ref() == Some(login)),
		password: answer.password == password,
	})?;

	let next_due = schedule::due_after(0, today)?;
	state.entries.push(Entry {
		label: label.clone(),
		login_hash: login.as_deref().map(secret::hash).transpose()?,
		password_hash: secret::hash(&password)?,
		step: 0,
		next_due,
	});
	state.save()?;
	ui.say(&format!("✓ saved \"{label}\", first practice on {next_due}"));
	ui.finish()
}

pub(crate) fn drill(ui: &mut dyn Ui, state: &mut State, today: Date) -> anyhow::Result<()> {
	let due: Vec<usize> =
		state.entries.iter().enumerate().filter(|(_, entry)| entry.is_due(today)).map(|(index, _)| index).collect();
	if due.is_empty() {
		ui.say("Nothing to practice today");
		return ui.finish();
	}

	for index in due {
		let entry = &state.entries[index];
		let label = entry.label.clone();
		let with_login = entry.login_hash.is_some();
		let check = ask(ui, &label, with_login).map(|answer| verify(entry, &answer))?;
		ui.say(&check.summary());

		let outcome = if check.passed() { Outcome::Recalled } else { Outcome::Forgot };
		let entry = &mut state.entries[index];
		entry.step = schedule::next_step(entry.step, outcome);
		entry.next_due = schedule::due_after(entry.step, today)?;
		let next_due = entry.next_due;
		state.save()?;

		if outcome == Outcome::Forgot {
			ui.say(&format!("Type it {REPEATS_AFTER_FORGET} times in a row"));
			let entry = &state.entries[index];
			repeat(ui, &label, with_login, REPEATS_AFTER_FORGET, |answer| verify(entry, answer))?;
		}
		ui.say(&format!("{label}: next on {next_due}"));
	}
	ui.finish()
}

pub(crate) fn list(state: &State, today: Date) -> anyhow::Result<()> {
	if state.entries.is_empty() {
		println!("No passwords yet, add one with `pwdrill create`");
		return Ok(());
	}

	let width = state.entries.iter().map(|entry| entry.label.chars().count()).max().unwrap_or_default();
	let mut entries: Vec<&Entry> = state.entries.iter().collect();
	entries.sort_by_key(|entry| entry.next_due);
	for entry in entries {
		let fields = if entry.login_hash.is_some() { "login + password" } else { "password" };
		let when = match today.until(entry.next_due)?.get_days() {
			..=0 => "due".to_owned(),
			1 => "tomorrow".to_owned(),
			days => format!("in {days} days"),
		};
		println!("{:<width$}  {fields:<16}  {when}", entry.label);
	}
	Ok(())
}

pub(crate) fn due(state: &State, today: Date) {
	let labels = state.due_labels(today);
	if !labels.is_empty() {
		println!("{} due: {}", labels.len(), labels.join(", "));
	}
}

pub(crate) fn remove(state: &mut State, label: &str) -> anyhow::Result<()> {
	let Some(index) = state.entries.iter().position(|entry| entry.label == label) else {
		bail!("no password labeled \"{label}\"");
	};
	if Confirm::new(&format!("Remove \"{label}\"?")).with_default(false).prompt().map_err(ui::from_inquire)? {
		state.entries.remove(index);
		state.save()?;
	}
	Ok(())
}

fn ask(ui: &mut dyn Ui, label: &str, with_login: bool) -> anyhow::Result<Answer> {
	let login = with_login.then(|| ui.text(&format!("{label} · login:"))).transpose()?;
	let password = ui.secret(&format!("{label} · password:"))?;
	Ok(Answer { login, password })
}

fn verify(entry: &Entry, answer: &Answer) -> Check {
	Check {
		login: entry
			.login_hash
			.as_deref()
			.map(|hash| answer.login.as_deref().is_some_and(|login| secret::matches(login, hash))),
		password: secret::matches(&answer.password, &entry.password_hash),
	}
}

fn repeat(
	ui: &mut dyn Ui,
	label: &str,
	with_login: bool,
	times: usize,
	check: impl Fn(&Answer) -> Check,
) -> anyhow::Result<()> {
	let mut streak = 0;
	while streak < times {
		let result = check(&ask(ui, label, with_login)?);
		streak = if result.passed() { streak + 1 } else { 0 };
		ui.say(&format!("{}  {streak}/{times}", result.summary()));
	}
	Ok(())
}

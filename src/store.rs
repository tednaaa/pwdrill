use std::{
	env,
	fs::{self, File, OpenOptions, TryLockError},
	io::{ErrorKind, Write as _},
	os::unix::fs::OpenOptionsExt as _,
	path::PathBuf,
};

use anyhow::{Context as _, bail};
use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::secret::Hash;

const PATH_ENV: &str = "PWDRILL_STATE";

#[derive(Default, Serialize, Deserialize)]
pub(crate) struct State {
	pub(crate) entries: Vec<Entry>,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Entry {
	pub(crate) label: String,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub(crate) login_hash: Option<Hash>,
	pub(crate) password_hash: Hash,
	pub(crate) step: usize,
	pub(crate) next_due: Date,
}

impl Entry {
	pub(crate) fn is_due(&self, today: Date) -> bool {
		self.next_due <= today
	}
}

impl State {
	pub(crate) fn due_labels(&self, today: Date) -> Vec<&str> {
		self.entries.iter().filter(|entry| entry.is_due(today)).map(|entry| entry.label.as_str()).collect()
	}

	pub(crate) fn load() -> anyhow::Result<Self> {
		let path = path()?;
		match fs::read_to_string(&path) {
			Ok(json) => serde_json::from_str(&json).with_context(|| format!("parsing {}", path.display())),
			Err(e) if e.kind() == ErrorKind::NotFound => Ok(Self::default()),
			Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
		}
	}

	pub(crate) fn save(&self) -> anyhow::Result<()> {
		let path = path()?;
		if let Some(dir) = path.parent() {
			fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
		}
		let draft = path.with_extension("json.draft");
		let mut file = OpenOptions::new()
			.write(true)
			.create(true)
			.truncate(true)
			.mode(0o600)
			.open(&draft)
			.with_context(|| format!("writing {}", draft.display()))?;
		file.write_all(serde_json::to_string_pretty(self)?.as_bytes())?;
		file.sync_all()?;
		fs::rename(&draft, &path).with_context(|| format!("replacing {}", path.display()))
	}
}

pub(crate) fn lock() -> anyhow::Result<File> {
	let path = path()?.with_extension("lock");
	if let Some(dir) = path.parent() {
		fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
	}
	let file = File::create(&path).with_context(|| format!("opening {}", path.display()))?;
	match file.try_lock() {
		Ok(()) => Ok(file),
		Err(TryLockError::WouldBlock) => bail!("pwdrill is already open in another window"),
		Err(TryLockError::Error(error)) => Err(error).with_context(|| format!("locking {}", path.display())),
	}
}

pub(crate) fn path() -> anyhow::Result<PathBuf> {
	if let Some(path) = env::var_os(PATH_ENV).filter(|path| !path.is_empty()) {
		return Ok(PathBuf::from(path));
	}
	Ok(dirs::data_dir().context("no data directory for this user")?.join("pwdrill").join("state.json"))
}

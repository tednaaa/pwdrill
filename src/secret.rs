use anyhow::{Context as _, anyhow};
use argon2::{
	Algorithm, Argon2, Params, Version,
	password_hash::{phc::Salt, try_generate_salt},
};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};

const MEMORY_KIB: u32 = 64 * 1024; // 64 MiB
const ITERATIONS: u32 = 3;
const PARALLELISM: u32 = 1;
const KEPT_BYTES: usize = 3;

#[derive(Serialize, Deserialize)]
pub(crate) struct Hash {
	memory_kib: u32,
	iterations: u32,
	parallelism: u32,
	#[serde(serialize_with = "serialize_salt", deserialize_with = "deserialize_salt")]
	salt: Salt,
	kept: [u8; KEPT_BYTES],
}

impl Hash {
	pub(crate) fn new(secret: &str) -> anyhow::Result<Self> {
		let salt = Salt::new(&try_generate_salt().map_err(|e| anyhow!("{e}"))?).map_err(|e| anyhow!("{e}"))?;
		Self::with_params(secret, MEMORY_KIB, ITERATIONS, PARALLELISM, salt)
	}

	fn with_params(secret: &str, memory_kib: u32, iterations: u32, parallelism: u32, salt: Salt) -> anyhow::Result<Self> {
		let mut hash = Self { memory_kib, iterations, parallelism, salt, kept: [0; KEPT_BYTES] };
		hash.kept = hash.derive(secret)?;
		Ok(hash)
	}

	pub(crate) fn matches(&self, secret: &str) -> bool {
		self.derive(secret).is_ok_and(|kept| kept == self.kept)
	}

	fn derive(&self, secret: &str) -> anyhow::Result<[u8; KEPT_BYTES]> {
		let params = Params::new(self.memory_kib, self.iterations, self.parallelism, None).map_err(|e| anyhow!("{e}"))?;
		let mut output = [0; Params::DEFAULT_OUTPUT_LEN];
		Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
			.hash_password_into(secret.as_bytes(), &self.salt, &mut output)
			.map_err(|e| anyhow!("{e}"))?;
		output.first_chunk().copied().context("argon2 output is shorter than the kept bytes")
	}
}

fn serialize_salt<S: Serializer>(salt: &Salt, serializer: S) -> Result<S::Ok, S::Error> {
	serializer.collect_str(salt)
}

fn deserialize_salt<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Salt, D::Error> {
	String::deserialize(deserializer)?.parse().map_err(D::Error::custom)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn hash_matches_only_its_secret() {
		let hash = Hash::with_params("correct horse battery staple", 8, 1, 1, Salt::new(&[7; 16]).unwrap()).unwrap();
		assert!(hash.matches("correct horse battery staple"));
		assert!(!hash.matches("correct horse battery stapler"));
	}
}

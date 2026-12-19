use anyhow::anyhow;
use argon2::{Algorithm, Argon2, Params, PasswordHasher as _, PasswordVerifier as _, Version};

const MEMORY_KIB: u32 = 64 * 1024; // 64 MiB
const ITERATIONS: u32 = 3;
const PARALLELISM: u32 = 1;

pub(crate) fn hash(secret: &str) -> anyhow::Result<String> {
	let params = Params::new(MEMORY_KIB, ITERATIONS, PARALLELISM, None).map_err(|e| anyhow!("{e}"))?;
	Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
		.hash_password(secret.as_bytes())
		.map(|hash| hash.to_string())
		.map_err(|e| anyhow!("{e}"))
}

pub(crate) fn matches(secret: &str, hash: &str) -> bool {
	Argon2::default().verify_password(secret.as_bytes(), hash).is_ok()
}

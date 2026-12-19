use jiff::{ToSpan as _, civil::Date};

const INTERVAL_DAYS: [i64; 7] = [1, 3, 7, 14, 30, 60, 90];
const STEPS_DROPPED_ON_FORGET: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
	Recalled,
	Forgot,
}

pub(crate) fn next_step(step: usize, outcome: Outcome) -> usize {
	match outcome {
		Outcome::Recalled => (step + 1).min(INTERVAL_DAYS.len() - 1),
		Outcome::Forgot => step.saturating_sub(STEPS_DROPPED_ON_FORGET),
	}
}

pub(crate) fn due_after(step: usize, today: Date) -> anyhow::Result<Date> {
	let days = INTERVAL_DAYS[step.min(INTERVAL_DAYS.len() - 1)];
	Ok(today.checked_add(days.days())?)
}

#[cfg(test)]
mod tests {
	use jiff::civil::date;

	use super::*;

	#[test]
	fn recalling_climbs_one_step_up_to_the_last() {
		assert_eq!(next_step(0, Outcome::Recalled), 1);
		assert_eq!(next_step(6, Outcome::Recalled), 6);
	}

	#[test]
	fn forgetting_drops_two_steps_down_to_the_first() {
		assert_eq!(next_step(4, Outcome::Forgot), 2);
		assert_eq!(next_step(1, Outcome::Forgot), 0);
	}

	#[test]
	fn due_date_is_today_plus_the_step_interval() {
		let today = date(2026, 12, 19);
		assert_eq!(due_after(0, today).unwrap(), date(2026, 12, 20));
		assert_eq!(due_after(6, today).unwrap(), date(2027, 3, 19));
	}
}

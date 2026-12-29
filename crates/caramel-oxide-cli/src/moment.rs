// Copyright (C) 2026 Petar Djukic
// SPDX-License-Identifier: GPL-3.0-only
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, version 3 of the License.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.

//! A moment as the lines of a run's end name it (srd023-the-run R2.3).

use std::time::{SystemTime, UNIX_EPOCH};

const SECONDS_OF_A_DAY: u64 = 24 * 60 * 60;

/// The days from 0000-03-01 to 1970-01-01.
const DAYS_BEFORE_THE_EPOCH: u64 = 719_468;

/// The days of 400 years, after which the calendar begins again, of 100, of 4,
/// and of one, each without the day that the last year of it may add.
const DAYS_OF_AN_ERA: u64 = 146_097;
const DAYS_OF_A_CENTURY: u64 = 36_524;
const DAYS_OF_FOUR_YEARS: u64 = 1_460;
const DAYS_OF_A_YEAR: u64 = 365;

/// Writes `moment` as its date and time in UTC, `2026-12-03T14:33:06Z`. The
/// standard library knows no time zone, and a letter says which one it is.
pub(crate) fn utc(moment: SystemTime) -> String {
    // A clock before 1970 is wrong by so much that its beginning does as well.
    let seconds = moment
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let (year, month, day) = date(seconds / SECONDS_OF_A_DAY);
    let second = seconds % SECONDS_OF_A_DAY;
    let (hour, minute, second) = (second / 3600, second / 60 % 60, second % 60);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// Returns the year, the month, and the day that begins `days` after 1970-01-01
/// in the Gregorian calendar.
fn date(days: u64) -> (u64, u64, u64) {
    // A year begins in March here, so the day that a leap year adds is its last.
    let days = days + DAYS_BEFORE_THE_EPOCH;
    let (era, day) = (days / DAYS_OF_AN_ERA, days % DAYS_OF_AN_ERA);
    let leap_days = day / DAYS_OF_FOUR_YEARS - day / DAYS_OF_A_CENTURY + day / (DAYS_OF_AN_ERA - 1);
    let year = (day - leap_days) / DAYS_OF_A_YEAR;
    let day = day - (year * DAYS_OF_A_YEAR + year / 4 - year / 100);
    // Five months from March have 153 days, and so have the next five.
    let month = (5 * day + 2) / 153;
    let day = day - (153 * month + 2) / 5 + 1;
    let year = era * 400 + year + month / 10;
    (year, (month + 2) % 12 + 1, day)
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, UNIX_EPOCH};

    use super::{date, utc};

    #[test]
    fn a_moment_is_its_date_and_time_in_utc() {
        for (seconds, want) in [
            (0, "1970-01-01T00:00:00Z"),
            (951_782_400, "2000-02-29T00:00:00Z"),
            (1_709_251_199, "2024-02-29T23:59:59Z"),
            (1_709_251_200, "2024-03-01T00:00:00Z"),
            (1_796_308_386, "2026-12-03T14:33:06Z"),
            (4_107_542_400, "2100-03-01T00:00:00Z"),
        ] {
            let moment = UNIX_EPOCH + Duration::from_secs(seconds);
            assert_eq!(utc(moment), want);
        }
    }

    #[test]
    fn each_day_follows_the_one_before() {
        let mut before = (1969, 12, 31);
        // Five hundred years hold a year of each kind.
        for days in 0..500 * 366 {
            let (year, month, day) = before;
            let leap = year % 4 == 0 && year % 100 != 0 || year % 400 == 0;
            let last = match month {
                2 => 28 + u64::from(leap),
                4 | 6 | 9 | 11 => 30,
                _ => 31,
            };
            let want = match (month, day) {
                (12, 31) => (year + 1, 1, 1),
                _ if day == last => (year, month + 1, 1),
                _ => (year, month, day + 1),
            };
            before = date(days);
            assert_eq!(before, want);
        }
    }
}

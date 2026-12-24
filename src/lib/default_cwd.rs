//! Translated from pi-web lib/default-cwd.ts.

pub use crate::lib::default_cwd_name::{local_date_stamp, LocalDate, DEFAULT_CWD_PARENT};

fn join_path(home: &str, parts: &[&str]) -> String {
    let mut out = home.trim_end_matches('/').to_string();
    for part in parts {
        out.push('/');
        out.push_str(part.trim_matches('/'));
    }
    out
}

/// `defaultCwdPath(now, home)`: `path.join(home, "pi-cwd", localDateStamp(now))`.
pub fn default_cwd_path_with_date(home: &str, date: LocalDate) -> String {
    join_path(home, &[DEFAULT_CWD_PARENT, &local_date_stamp(date)])
}

/// `defaultCwdPath` from a Unix time and local UTC offset (see default_cwd_name).
pub fn default_cwd_path(home: &str, unix_seconds: i64, utc_offset_seconds: i64) -> String {
    join_path(
        home,
        &[
            DEFAULT_CWD_PARENT,
            &crate::lib::default_cwd_name::local_date_stamp_from_unix_seconds(unix_seconds, utc_offset_seconds),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_path_is_under_the_home_pi_cwd_folder() {
        assert_eq!(
            default_cwd_path_with_date("/home/me", LocalDate { year: 2024, month: 5, day: 6 }),
            "/home/me/pi-cwd/20240506"
        );
        assert_eq!(
            default_cwd_path_with_date("/home/me/", LocalDate { year: 2024, month: 5, day: 6 }),
            "/home/me/pi-cwd/20240506"
        );
    }

    #[test]
    fn default_path_from_unix_time_matches_the_date_stamp() {
        // 2024-01-01T12:00:00Z.
        assert_eq!(
            default_cwd_path("/root", 1_704_110_400, 0),
            "/root/pi-cwd/20240101"
        );
    }
}

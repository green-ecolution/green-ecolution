//! What the binary prints. The functions take the library's types and return
//! lines; the operator of an init container has nothing else to go by.

use std::collections::HashSet;

use app::history::{
    HistoryError, Measurement, Report,
    snapshot::{Difference, Side},
};
use sqlx::migrate::{MigrateError, Migrator};

pub const SWITCH_NOT_DONE: &str = "Nothing was switched. Old migrations that were applied stay applied; a server older than the last of them no longer fits this database.";

/// Progress goes to stdout, what went wrong to stderr.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Lines {
    pub stdout: Vec<String>,
    pub stderr: Vec<String>,
}

impl Lines {
    pub fn print(&self) {
        for line in &self.stdout {
            println!("{line}");
        }
        for line in &self.stderr {
            eprintln!("{line}");
        }
    }
}

/// A migration of the old history that was pending when `up` started.
pub type Pending = (i64, String);

/// `pending` is what `up` found missing in the old history, in the order sqlx
/// applies it; `was_legacy` says the database carried the old history.
pub fn up(
    pending: &[Pending],
    was_legacy: bool,
    result: &Result<Option<Report>, HistoryError>,
) -> Lines {
    let applied_first = match result {
        Ok(Some(report)) => report.applied_first,
        Ok(None) => 0,
        Err(error) => error.applied_first().unwrap_or(0),
    };
    let mut lines = Lines::default();
    lines.stdout.extend(
        pending
            .iter()
            .take(applied_first)
            .map(|(version, description)| format!("applied old migration {version} {description}")),
    );
    match result {
        Ok(Some(report)) => lines.stdout.extend(switched(report)),
        Ok(None) => {}
        Err(HistoryError::AfterSwitch { report, .. }) => lines.stdout.extend(switched(report)),
        Err(_) => {}
    }
    if let Err(error) = result {
        lines.stderr = failure(error, was_legacy);
    }
    lines
}

fn switched(report: &Report) -> Vec<String> {
    let mut lines = vec![format!(
        "switched to the new migration history: {} rows of _sqlx_migrations became {}",
        report.old_rows, report.new_rows
    )];
    for measurement in &report.measurements {
        lines.push(format!(
            "{}: {} before, {} after",
            measurement.table, measurement.before, measurement.after
        ));
    }
    lines.extend(report.measurements.iter().filter_map(lost_rows));
    lines
}

fn lost_rows(measurement: &Measurement) -> Option<String> {
    let lost = measurement.lost();
    (lost > 0).then(|| {
        format!(
            "warning: {} has {lost} {} fewer than before the old migrations ({} before, {} after)",
            measurement.table,
            if lost == 1 { "row" } else { "rows" },
            measurement.before,
            measurement.after
        )
    })
}

/// The closing sentence appears only where it is true: the switch did not
/// happen, and the database was on the old history.
fn failure(error: &HistoryError, was_legacy: bool) -> Vec<String> {
    match error {
        HistoryError::Deviates { differences, .. } => {
            let mut lines = deviation(differences);
            lines.push(SWITCH_NOT_DONE.to_owned());
            lines
        }
        HistoryError::Mixed { old, new } => vec![format!(
            "error: _sqlx_migrations holds migrations of the old history ({}) and of the new one \
             ({}) at once, which no run of this program leaves behind; nothing was changed, \
             check that this is the database you meant",
            versions(old),
            versions(new)
        )],
        HistoryError::Migrate {
            applied_first,
            source: MigrateError::VersionMissing(version),
        } => {
            let kept = app::history::kept(*applied_first);
            let mut lines = vec![if was_legacy {
                format!(
                    "error: the database holds migration {version}, which this image does not \
                     know; probably a newer image ran against it before{kept}"
                )
            } else {
                format!(
                    "error: migration {version} is applied but neither the core nor a registered \
                     module ships it. Was a module removed from app::modules::registered()? Its \
                     code may go, its migrations may not: keep them in the history \
                     server::migrations assembles and drop its tables with a new migration."
                )
            }];
            lines.extend(was_legacy.then(|| SWITCH_NOT_DONE.to_owned()));
            lines
        }
        HistoryError::Migrate { .. } | HistoryError::Database { .. } => {
            let mut lines = vec![format!("error: {error}")];
            lines.extend(was_legacy.then(|| SWITCH_NOT_DONE.to_owned()));
            lines
        }
        HistoryError::WrongSchema { .. }
        | HistoryError::Unconfirmed { .. }
        | HistoryError::AfterSwitch { .. } => vec![format!("error: {error}")],
    }
}

/// For the history error of a command that is no `up`.
pub fn error(error: &HistoryError) -> Vec<String> {
    match error {
        HistoryError::Deviates { differences, .. } => deviation(differences),
        other => failure(other, false),
    }
}

pub fn deviation(differences: &[Difference]) -> Vec<String> {
    let mut lines = vec![format!(
        "error: the schema of this database differs from the one the new migration history \
         creates ({} {})",
        differences.len(),
        if differences.len() == 1 {
            "difference"
        } else {
            "differences"
        }
    )];
    lines.extend(differences.iter().map(|difference| {
        let side = match difference.side {
            Side::OnlyInstance => "only here",
            Side::OnlyExpected => "missing here",
        };
        format!("{side}: {}", difference.object)
    }));
    lines
}

/// A few versions in full, a long list by its ends.
fn versions(versions: &[i64]) -> String {
    match versions {
        [] => "none".to_owned(),
        [first, .., last] if versions.len() > 4 => {
            format!("{first} to {last}, {} in all", versions.len())
        }
        some => some
            .iter()
            .map(i64::to_string)
            .collect::<Vec<_>>()
            .join(", "),
    }
}

/// The marked list of every migration of `history`.
pub fn marked_list(history: &Migrator, applied: &HashSet<i64>) -> Vec<String> {
    history
        .iter()
        .map(|migration| {
            let mark = if applied.contains(&migration.version) {
                "[x]"
            } else {
                "[ ]"
            };
            format!("{mark} {} {}", migration.version, migration.description)
        })
        .collect()
}

pub struct LegacyStatus<'a> {
    pub applied: usize,
    pub total: usize,
    pub pending: &'a [Pending],
    /// Ordinary migrations of the new history that follow the bases.
    pub later: &'a [Pending],
    pub bases: usize,
}

/// `rehearsal` is the comparison of a database that has nothing pending, and
/// `None` while the old migrations are missing.
pub fn legacy_status(status: &LegacyStatus, rehearsal: Option<&[Difference]>) -> (Lines, bool) {
    let mut lines = Lines::default();
    lines.stdout.push(format!(
        "old history, {} of {} applied",
        status.applied, status.total
    ));
    lines.stdout.extend(
        status
            .pending
            .iter()
            .map(|(version, description)| format!("[ ] {version} {description}")),
    );
    let mut ready = true;
    match rehearsal {
        None => lines
            .stdout
            .push("the comparison needs them applied; rehearse on a restored backup".to_owned()),
        Some([]) => lines.stdout.push(format!(
            "ready to switch: {} rows become {}",
            status.applied, status.bases
        )),
        Some(differences) => {
            lines.stderr = deviation(differences);
            ready = false;
        }
    }
    if !status.later.is_empty() {
        lines.stdout.push(format!(
            "after the switch, {} later {} pending: {}",
            status.later.len(),
            if status.later.len() == 1 {
                "migration is"
            } else {
                "migrations are"
            },
            status
                .later
                .iter()
                .map(|(version, description)| format!("{version} {description}"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    (lines, ready)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(measurements: Vec<Measurement>) -> Report {
        Report {
            applied_first: 2,
            old_rows: 107,
            new_rows: 5,
            measurements,
        }
    }

    fn measurement(table: &'static str, before: i64, after: i64) -> Measurement {
        Measurement {
            table,
            before,
            after,
        }
    }

    fn pending() -> Vec<Pending> {
        vec![
            (1, "first".into()),
            (2, "second".into()),
            (3, "third".into()),
        ]
    }

    #[test]
    fn a_lower_count_gets_a_warning_line_and_the_switch_still_counts() {
        let result = Ok(Some(report(vec![
            measurement("sensor_data", 14358, 14356),
            measurement("sensor_data_ability_values", 5, 6),
            measurement("sensor_quality_acknowledgements", 3, 2),
        ])));

        let lines = up(&pending(), true, &result);

        assert_eq!(
            lines.stdout,
            [
                "applied old migration 1 first",
                "applied old migration 2 second",
                "switched to the new migration history: 107 rows of _sqlx_migrations became 5",
                "sensor_data: 14358 before, 14356 after",
                "sensor_data_ability_values: 5 before, 6 after",
                "sensor_quality_acknowledgements: 3 before, 2 after",
                "warning: sensor_data has 2 rows fewer than before the old migrations (14358 before, 14356 after)",
                "warning: sensor_quality_acknowledgements has 1 row fewer than before the old migrations (3 before, 2 after)",
            ]
        );
        assert!(lines.stderr.is_empty());
    }

    #[test]
    fn nothing_to_report_prints_nothing() {
        assert_eq!(up(&[], false, &Ok(None)), Lines::default());
    }

    fn after_switch() -> HistoryError {
        HistoryError::AfterSwitch {
            report: report(vec![measurement("sensor_data", 1, 1)]),
            source: MigrateError::Dirty(20991231000000),
        }
    }

    #[test]
    fn a_failure_after_the_switch_reports_the_switch_first_and_does_not_deny_it() {
        let lines = up(&pending(), true, &Err(after_switch()));

        assert_eq!(lines.stdout.len(), 4);
        assert!(lines.stdout[2].starts_with("switched to the new migration history"));
        assert_eq!(lines.stderr.len(), 1);
        assert!(
            lines.stderr[0]
                .starts_with("error: the switch to the new migration history is complete")
        );
    }

    #[test]
    fn the_closing_sentence_stands_only_where_nothing_was_switched() {
        let sql = || sqlx::Error::PoolTimedOut;
        let cases = [
            (
                HistoryError::Database {
                    applied_first: Some(1),
                    source: sql(),
                },
                true,
                true,
            ),
            (
                HistoryError::Database {
                    applied_first: Some(0),
                    source: sql(),
                },
                false,
                false,
            ),
            (
                HistoryError::Unconfirmed {
                    applied_first: 1,
                    source: sql(),
                },
                true,
                false,
            ),
            (after_switch(), true, false),
            (
                HistoryError::Migrate {
                    applied_first: Some(1),
                    source: MigrateError::Dirty(7),
                },
                true,
                true,
            ),
            (
                HistoryError::WrongSchema {
                    schema: "a".into(),
                    current: None,
                },
                true,
                false,
            ),
            (
                HistoryError::Deviates {
                    applied_first: 0,
                    differences: vec![Difference {
                        side: Side::OnlyInstance,
                        object: "table x".into(),
                    }],
                },
                true,
                true,
            ),
        ];
        for (error, was_legacy, closes) in cases {
            let lines = up(&pending(), was_legacy, &Err(error));
            assert_eq!(
                lines.stderr.last().map(String::as_str) == Some(SWITCH_NOT_DONE),
                closes,
                "{lines:#?}"
            );
        }
    }

    #[test]
    fn a_stop_names_the_old_migrations_that_stay() {
        let error = HistoryError::Migrate {
            applied_first: Some(2),
            source: MigrateError::Dirty(3),
        };

        let lines = up(&pending(), true, &Err(error));

        assert_eq!(lines.stdout.len(), 2);
        assert!(
            lines.stderr[0].ends_with("old migrations applied before that, which stay: 2"),
            "{lines:#?}"
        );
    }

    #[test]
    fn both_histories_are_named_in_one_sentence() {
        let lines = failure(
            &HistoryError::Mixed {
                old: (1..=107).collect(),
                new: vec![20261218100400],
            },
            true,
        );

        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains("1 to 107, 107 in all"), "{}", lines[0]);
        assert!(lines[0].contains("(20261218100400)"), "{}", lines[0]);
    }

    #[test]
    fn a_legacy_status_lists_what_it_found() {
        let status = LegacyStatus {
            applied: 1,
            total: 3,
            pending: &pending()[1..],
            later: &[(9, "later".into())],
            bases: 5,
        };

        let (lines, ready) = legacy_status(&status, None);

        assert!(ready);
        assert_eq!(
            lines.stdout,
            [
                "old history, 1 of 3 applied",
                "[ ] 2 second",
                "[ ] 3 third",
                "the comparison needs them applied; rehearse on a restored backup",
                "after the switch, 1 later migration is pending: 9 later",
            ]
        );
    }

    #[test]
    fn a_legacy_status_without_differences_is_ready() {
        let status = LegacyStatus {
            applied: 107,
            total: 107,
            pending: &[],
            later: &[],
            bases: 5,
        };

        let (lines, ready) = legacy_status(&status, Some(&[]));

        assert!(ready);
        assert_eq!(
            lines.stdout,
            [
                "old history, 107 of 107 applied",
                "ready to switch: 107 rows become 5"
            ]
        );
    }
}

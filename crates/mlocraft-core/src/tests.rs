use super::*;

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

mod persistence;
mod queries_and_filters;
mod recurrence;
mod reporting_and_rules;
mod sync_operations;
mod tree_operations;
mod workspace_basics;

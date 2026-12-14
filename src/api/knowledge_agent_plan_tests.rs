//! execute_plan's result and progress for the cases the other tests don't
//! reach: a partly failed plan, the tool-call budget spent without an
//! error code, and a failed call's progress.

use super::*;

fn call(path: &str, n: i64) -> CallRecord {
    CallRecord::new(path, format!("{path}:1:{n}"), "{}", n)
}

#[test]
fn a_plan_with_a_failed_call_is_partial() {
    let ok = call("files.read", 1);
    let mut failed = call("files.search", 2);
    failed.error_code = Some("NOT_FOUND".into());
    let v = plan_output(
        &PlanEnd::Returned("done".into()),
        &[ok, failed],
        2,
        false,
        5,
        9,
    );
    assert_eq!(v["result"]["success"], true);
    assert_eq!(v["result"]["outcome"], "partial");
    assert_eq!(v["primitiveCalls"].as_array().unwrap().len(), 2);
    assert_eq!(v["codeExecutionMs"], 5);
    assert_eq!(v["totalDurationMs"], 9);
}

#[test]
fn a_plan_stopped_by_its_budget_says_so() {
    let v = plan_output(
        &PlanEnd::Failed {
            code: String::new(),
            message: "stopped".into(),
            retriable: true,
        },
        &[],
        25,
        true,
        0,
        0,
    );
    assert_eq!(
        v["result"]["output"],
        "<code_output>\nWorkflow (tool-call budget exhausted) did not complete: stopped\n</code_output>"
    );
    assert_eq!(v["result"]["fuelExhausted"], true);
    assert_eq!(v["result"]["retriable"], true);
    // No calls: none listed.
    assert!(v.get("primitiveCalls").is_none());
}

#[test]
fn a_failed_calls_progress_carries_its_error_and_no_output() {
    let mut rec = call("files.read", 3);
    rec.error_code = Some("ACCESS_DENIED".into());
    rec.ended = 7;
    let v = progress(&rec, true);
    assert_eq!(v["phase"], "finished");
    assert_eq!(v["errorCode"], "ACCESS_DENIED");
    assert_eq!(v["endedAt"], 7);
    assert!(v.get("output").is_none());
    // Started: no end, output or error yet.
    let v = progress(&rec, false);
    assert_eq!(v["phase"], "started");
    assert!(v.get("endedAt").is_none() && v.get("errorCode").is_none());
}

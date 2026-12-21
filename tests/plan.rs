//! Publish ordering and rate-limit parsing.

use publish_kit::{publish_order, retry_after};

const METADATA: &str = r#"{
  "packages": [
    {"id": "app 0.3.0", "name": "app", "version": "0.3.0", "publish": null,
     "dependencies": [
       {"name": "core", "kind": null, "target": null},
       {"name": "testkit", "kind": "dev", "target": null}
     ]},
    {"id": "core 0.3.0", "name": "core", "version": "0.3.0", "publish": null,
     "dependencies": [{"name": "macros", "kind": null, "target": null}]},
    {"id": "macros 0.3.0", "name": "macros", "version": "0.3.0", "publish": null,
     "dependencies": []},
    {"id": "testkit 0.3.0", "name": "testkit", "version": "0.3.0", "publish": [],
     "dependencies": []},
    {"id": "unrelated 9.9.9", "name": "unrelated", "version": "9.9.9", "publish": null,
     "dependencies": []}
  ],
  "workspace_members": ["app 0.3.0", "core 0.3.0", "macros 0.3.0", "testkit 0.3.0"]
}"#;

#[test]
fn orders_dependencies_first() {
    let plan = publish_order(METADATA).expect("orders");
    let names: Vec<&str> = plan.steps.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, vec!["macros", "core", "app"], "dependencies first");
    let core = plan.steps.get(1).expect("core after macros");
    assert_eq!(core.depends_on, vec!["macros"]);
    let app = plan.steps.last().expect("app last");
    assert_eq!(
        app.depends_on,
        vec!["core"],
        "dev-deps do not constrain order"
    );
}

#[test]
fn skips_unpublishable_crates() {
    let plan = publish_order(METADATA).expect("orders");
    assert!(!plan.steps.iter().any(|s| s.name == "testkit"));
}

#[test]
fn member_crates_only() {
    let plan = publish_order(METADATA).expect("orders");
    assert!(!plan.steps.iter().any(|s| s.name == "unrelated"));
}

#[test]
fn detects_cycles() {
    let cyclic = r#"{
      "packages": [
        {"id": "a", "name": "a", "version": "0.1.0", "publish": null,
         "dependencies": [{"name": "b", "kind": null, "target": null}]},
        {"id": "b", "name": "b", "version": "0.1.0", "publish": null,
         "dependencies": [{"name": "a", "kind": null, "target": null}]}
      ],
      "workspace_members": ["a", "b"]
    }"#;
    let err = publish_order(cyclic).expect_err("cycle");
    assert!(err.contains("cycle"), "{err}");
}

#[test]
fn parses_the_rate_limit_instant() {
    let msg = "error: failed to publish exec-ops v0.1.0 ... status 429 Too Many Requests): \
               You have published too many new crates ... Please try again after Mon, 14 Dec 2026 18:39:35 GMT.";
    // 2026-12-14 18:00:00 UTC = 1797232... use a computed known value:
    // days from epoch to 2026-12-14 = 20801 (verified independently).
    let reset = retry_after(msg, 0).expect("parses");
    assert_eq!(reset.as_secs(), 20_801 * 86_400 + 18 * 3_600 + 39 * 60 + 35);
}

#[test]
fn handles_past_and_unparseable() {
    let msg = "Please try again after Mon, 14 Dec 2026 18:39:35 GMT";
    assert_eq!(retry_after(msg, u64::MAX), Some(std::time::Duration::ZERO));
    assert_eq!(retry_after("boom", 0), None);
    assert_eq!(retry_after("try again after not a date", 0), None);
}

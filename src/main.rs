//! publish-kit CLI: dry-run by default.
//!
//! ```text
//! publish-kit order                 # dependency-ordered plan for this workspace
//! publish-kit preflight [--tag vX]  # local checks before anything irreversible
//! publish-kit publish --execute     # publish in order with rate-limit waits
//! ```

use std::process::Command;
use std::time::Duration;

use publish_kit::{preflight, publish_order, retry_after};

fn metadata() -> String {
    let out = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .output()
        .expect("cargo metadata runs");
    String::from_utf8(out.stdout).expect("metadata is UTF-8")
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = args.first().map(String::as_str).unwrap_or("order");
    let plan = publish_order(&metadata()).expect("workspace metadata orders");

    match command {
        "order" => {
            for step in &plan.steps {
                println!("{} {}", step.name, step.version);
            }
        }
        "preflight" => {
            let tag = args
                .iter()
                .position(|a| a == "--tag")
                .and_then(|i| args.get(i + 1))
                .cloned();
            let crates: Vec<(String, String)> = plan
                .steps
                .iter()
                .map(|s| (s.name.clone(), s.version.clone()))
                .collect();
            let repo = std::env::current_dir().expect("cwd");
            let checks = preflight(&repo, &crates, tag.as_deref());
            let mut failed = 0;
            for check in &checks {
                match &check.result {
                    Ok(()) => println!("ok   {}", check.name),
                    Err(e) => {
                        failed += 1;
                        println!("FAIL {}: {e}", check.name);
                    }
                }
            }
            std::process::exit(i32::from(failed > 0));
        }
        "publish" => {
            let execute = args.iter().any(|a| a == "--execute");
            for step in &plan.steps {
                if !execute {
                    println!("would publish {} {}", step.name, step.version);
                    continue;
                }
                loop {
                    let out = Command::new("cargo")
                        .args(["publish", "-p", &step.name])
                        .output()
                        .expect("cargo publish runs");
                    if out.status.success() {
                        println!("published {} {}", step.name, step.version);
                        // Index wait: dependent crates resolve only once
                        // crates.io serves this one.
                        std::thread::sleep(Duration::from_secs(30));
                        break;
                    }
                    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
                    match retry_after(&stderr, publish_kit::ratelimit::now_unix()) {
                        Some(wait) => {
                            let wait = wait + Duration::from_secs(20);
                            println!("rate limited on {}: waiting {}s", step.name, wait.as_secs());
                            std::thread::sleep(wait);
                        }
                        None => {
                            eprintln!("publish {} failed:\n{stderr}", step.name);
                            std::process::exit(1);
                        }
                    }
                }
            }
        }
        other => {
            eprintln!("unknown command {other:?} (order | preflight | publish)");
            std::process::exit(2);
        }
    }
}

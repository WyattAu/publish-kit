//! Preflight checks that run before anything irreversible.

use std::process::Command;

/// One preflight result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    /// Short check name (`clean-tree`, `tag-agreement`, ...).
    pub name: &'static str,
    /// `Ok(())` or the failure reason.
    pub result: Result<(), String>,
}

impl Check {
    /// True when the check passed.
    #[must_use]
    pub fn passed(&self) -> bool {
        self.result.is_ok()
    }
}

/// Runs the local preflight checks for a release of `crate_names`
/// (name, version pairs) with an optional release tag (`v0.3.0`).
///
/// Checks: clean git tree, and when a tag is given, it agrees with at
/// least one crate version. The registry checks (fresh resolution,
/// post-publish smoke) are separate commands: they need network and are
/// the incident-driven ones (inc-uring-kit-engine-core-drift).
#[must_use]
pub fn preflight(
    repo: &std::path::Path,
    crates: &[(String, String)],
    tag: Option<&str>,
) -> Vec<Check> {
    let mut checks = Vec::new();

    let status = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(repo)
        .output();
    checks.push(Check {
        name: "clean-tree",
        result: match status {
            Ok(out) if out.stdout.is_empty() => Ok(()),
            Ok(_) => Err("working tree has uncommitted changes".into()),
            Err(e) => Err(format!("git status failed: {e}")),
        },
    });

    if let Some(tag) = tag {
        let expected = tag.trim_start_matches('v');
        let agrees = crates.iter().any(|(_, v)| v == expected);
        checks.push(Check {
            name: "tag-agreement",
            result: if agrees {
                Ok(())
            } else {
                Err(format!(
                    "tag {tag} matches no crate version (have {:?})",
                    crates.iter().map(|(_, v)| v.as_str()).collect::<Vec<_>>()
                ))
            },
        });
    }
    checks
}

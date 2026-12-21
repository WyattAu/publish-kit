//! Dependency-ordered publish plan from `cargo metadata`.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

/// One publishable crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishStep {
    /// Crate name.
    pub name: String,
    /// Crate version.
    pub version: String,
    /// Workspace crates it depends on directly.
    pub depends_on: Vec<String>,
}

/// The ordered plan.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PublishPlan {
    /// Steps in dependency order (a crate always follows its deps).
    pub steps: Vec<PublishStep>,
}

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
    workspace_members: Vec<String>,
}

#[derive(Deserialize)]
struct Package {
    id: String,
    name: String,
    version: String,
    #[serde(default)]
    publish: Option<Vec<String>>,
    dependencies: Vec<Dependency>,
}

#[derive(Deserialize)]
struct Dependency {
    name: String,
    kind: Option<String>,
    target: Option<String>,
}

/// Parses `cargo metadata --format-version 1 --no-deps` output and orders
/// the workspace's publishable crates so every crate follows its
/// workspace dependencies.
///
/// Dev-dependencies and target-specific dependencies are ignored (they do
/// not constrain publish order). A crate with `publish = []` is skipped.
///
/// # Errors
/// Invalid JSON, or a dependency cycle among workspace crates.
pub fn publish_order(metadata_json: &str) -> Result<PublishPlan, String> {
    let meta: Metadata = serde_json::from_str(metadata_json).map_err(|e| e.to_string())?;
    let members: BTreeSet<&String> = meta.workspace_members.iter().collect();

    let mut publishable: BTreeMap<String, PublishStep> = BTreeMap::new();
    for pkg in &meta.packages {
        if !members.contains(&pkg.id) {
            continue;
        }
        if matches!(pkg.publish.as_deref(), Some([])) {
            continue;
        }
        let depends_on: Vec<String> = pkg
            .dependencies
            .iter()
            .filter(|d| {
                d.kind.as_deref() != Some("dev")
                    && d.target.as_deref().is_none_or(|t| !t.contains("wasm"))
            })
            .map(|d| d.name.clone())
            .collect();
        publishable.insert(
            pkg.name.clone(),
            PublishStep {
                name: pkg.name.clone(),
                version: pkg.version.clone(),
                depends_on,
            },
        );
    }

    let mut steps = Vec::with_capacity(publishable.len());
    let mut placed: BTreeSet<String> = BTreeSet::new();
    while steps.len() < publishable.len() {
        let mut progress = false;
        for (name, step) in &publishable {
            if placed.contains(name) {
                continue;
            }
            let ready = step
                .depends_on
                .iter()
                .all(|dep| !publishable.contains_key(dep) || placed.contains(dep));
            if ready {
                steps.push(step.clone());
                placed.insert(name.clone());
                progress = true;
            }
        }
        if !progress {
            let remaining: Vec<_> = publishable
                .keys()
                .filter(|n| !placed.contains(*n))
                .cloned()
                .collect();
            return Err(format!("dependency cycle among: {remaining:?}"));
        }
    }
    Ok(PublishPlan { steps })
}

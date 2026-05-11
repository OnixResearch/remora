use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use changebot_core::{
    DependencyDeclaration, DependencyName, Ecosystem, Error, ManifestDiagnostic,
    ManifestObservation, RepositoryRef, Result, VersionText,
};
use toml_edit::{DocumentMut, Item};

const CARGO_MANIFEST_FILE: &str = "Cargo.toml";
const CARGO_LOCK_FILE: &str = "Cargo.lock";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CargoManifestDiscovery {
    root: PathBuf,
    limits: CargoDiscoveryLimits,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CargoDiscoveryLimits {
    pub max_depth: u32,
    pub max_manifests: u32,
}

impl CargoManifestDiscovery {
    pub fn new(root: PathBuf, limits: CargoDiscoveryLimits) -> Result<Self> {
        limits.validate()?;
        if !root.is_dir() {
            return Err(Error::InvalidPolicy {
                field: "cargo_discovery_root",
                reason: "repository root must be an existing directory".to_owned(),
            });
        }

        Ok(Self { root, limits })
    }

    pub fn discover(&self) -> Result<Vec<ManifestObservation>> {
        let mut manifest_paths = Vec::new();
        collect_cargo_manifests(&self.root, 0, self.limits, &mut manifest_paths)?;
        manifest_paths.sort();
        let workspace_dependencies = read_workspace_dependencies(&self.root)?;

        let mut observations = Vec::with_capacity(manifest_paths.len());
        for manifest_path in &manifest_paths {
            let observation =
                parse_manifest_observation(&self.root, manifest_path, &workspace_dependencies)?;
            observations.push(observation);
        }

        Ok(observations)
    }
}

impl crate::shell::PackageDiscoveryClient for CargoManifestDiscovery {
    fn discover_manifests(&self, _repository: &RepositoryRef) -> Result<Vec<ManifestObservation>> {
        self.discover()
    }
}

impl CargoDiscoveryLimits {
    pub const fn standard() -> Self {
        Self {
            max_depth: 12,
            max_manifests: 256,
        }
    }

    fn validate(self) -> Result<()> {
        if self.max_depth == 0 {
            return Err(Error::InvalidBound { field: "max_depth" });
        }
        if self.max_manifests == 0 {
            return Err(Error::InvalidBound {
                field: "max_manifests",
            });
        }

        Ok(())
    }
}

fn collect_cargo_manifests(
    directory: &Path,
    depth: u32,
    limits: CargoDiscoveryLimits,
    manifest_paths: &mut Vec<PathBuf>,
) -> Result<()> {
    if depth > limits.max_depth {
        return Ok(());
    }

    let entries = sorted_directory_entries(directory)?;
    for entry_path in &entries {
        if entry_path.is_dir() {
            if should_skip_directory(entry_path) {
                continue;
            }
            collect_cargo_manifests(entry_path, depth.saturating_add(1), limits, manifest_paths)?;
            continue;
        }

        if !is_cargo_manifest(entry_path) {
            continue;
        }

        let next_count = manifest_paths.len().saturating_add(1);
        let max_manifests =
            usize::try_from(limits.max_manifests).map_err(|_error| Error::InvalidPolicy {
                field: "max_manifests",
                reason: "manifest limit does not fit this platform".to_owned(),
            })?;
        if next_count > max_manifests {
            return Err(Error::BoundExceeded {
                field: "cargo_manifest_count",
                actual: u32::try_from(next_count).unwrap_or(u32::MAX),
                max: limits.max_manifests,
            });
        }
        manifest_paths.push(entry_path.clone());
    }

    Ok(())
}

fn sorted_directory_entries(directory: &Path) -> Result<Vec<PathBuf>> {
    let read_dir = fs::read_dir(directory).map_err(|error| Error::InvalidPolicy {
        field: "cargo_discovery_read_dir",
        reason: error.to_string(),
    })?;

    let mut entries = Vec::new();
    for entry in read_dir {
        let entry = entry.map_err(|error| Error::InvalidPolicy {
            field: "cargo_discovery_dir_entry",
            reason: error.to_string(),
        })?;
        entries.push(entry.path());
    }
    entries.sort();

    Ok(entries)
}

fn should_skip_directory(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return true;
    };

    matches!(name, ".git" | ".direnv" | "target" | "node_modules")
}

fn is_cargo_manifest(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name == CARGO_MANIFEST_FILE)
}

fn parse_manifest_observation(
    root: &Path,
    manifest_path: &Path,
    workspace_dependencies: &BTreeMap<String, String>,
) -> Result<ManifestObservation> {
    let content = fs::read_to_string(manifest_path).map_err(|error| Error::InvalidPolicy {
        field: "cargo_manifest_read",
        reason: error.to_string(),
    })?;

    let manifest_path_text = relative_path_text(root, manifest_path);
    let mut diagnostics = Vec::new();
    let dependencies = match content.parse::<DocumentMut>() {
        Ok(document) => collect_dependencies(
            &document,
            &manifest_path_text,
            workspace_dependencies,
            &mut diagnostics,
        ),
        Err(error) => {
            diagnostics.push(ManifestDiagnostic {
                manifest_path: manifest_path_text.clone(),
                message: format!("failed to parse Cargo manifest: {error}"),
            });
            Vec::new()
        }
    };

    Ok(ManifestObservation {
        ecosystem: Ecosystem::Cargo,
        manifest_path: manifest_path_text,
        lockfile_path: lockfile_path(root, manifest_path),
        dependencies,
        diagnostics,
    })
}

fn collect_dependencies(
    document: &DocumentMut,
    manifest_path: &str,
    workspace_dependencies: &BTreeMap<String, String>,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Vec<DependencyDeclaration> {
    let mut dependencies = Vec::new();
    collect_workspace_dependency_table(document, manifest_path, diagnostics, &mut dependencies);
    collect_dependency_table(
        document.get("dependencies"),
        manifest_path,
        workspace_dependencies,
        diagnostics,
        &mut dependencies,
    );
    collect_dependency_table(
        document.get("dev-dependencies"),
        manifest_path,
        workspace_dependencies,
        diagnostics,
        &mut dependencies,
    );
    collect_dependency_table(
        document.get("build-dependencies"),
        manifest_path,
        workspace_dependencies,
        diagnostics,
        &mut dependencies,
    );

    dependencies.sort_by(|left, right| {
        left.name
            .value
            .cmp(&right.name.value)
            .then(left.current_version.value.cmp(&right.current_version.value))
    });
    dependencies.dedup_by(|left, right| {
        left.name.value == right.name.value
            && left.current_version.value == right.current_version.value
    });
    dependencies
}

fn collect_workspace_dependency_table(
    document: &DocumentMut,
    manifest_path: &str,
    diagnostics: &mut Vec<ManifestDiagnostic>,
    dependencies: &mut Vec<DependencyDeclaration>,
) {
    let Some(workspace_table) = document.get("workspace").and_then(Item::as_table_like) else {
        return;
    };
    collect_dependency_table(
        workspace_table.get("dependencies"),
        manifest_path,
        &BTreeMap::new(),
        diagnostics,
        dependencies,
    );
}

fn collect_dependency_table(
    table_item: Option<&Item>,
    manifest_path: &str,
    workspace_dependencies: &BTreeMap<String, String>,
    diagnostics: &mut Vec<ManifestDiagnostic>,
    dependencies: &mut Vec<DependencyDeclaration>,
) {
    let Some(table) = table_item.and_then(Item::as_table_like) else {
        return;
    };

    for (name, item) in table.iter() {
        match dependency_version_text(item, name, workspace_dependencies) {
            Some(version) => dependencies.push(DependencyDeclaration {
                name: DependencyName {
                    value: name.to_owned(),
                },
                current_version: VersionText { value: version },
            }),
            None => diagnostics.push(ManifestDiagnostic {
                manifest_path: manifest_path.to_owned(),
                message: format!("dependency `{name}` does not declare a version requirement"),
            }),
        }
    }
}

fn dependency_version_text(
    item: &Item,
    name: &str,
    workspace_dependencies: &BTreeMap<String, String>,
) -> Option<String> {
    if let Some(version) = item.as_str() {
        return Some(version.to_owned());
    }

    let table = item.as_table_like()?;
    if table
        .get("workspace")
        .and_then(Item::as_bool)
        .unwrap_or(false)
    {
        return workspace_dependencies.get(name).cloned();
    }
    table.get("version")?.as_str().map(str::to_owned)
}

fn read_workspace_dependencies(root: &Path) -> Result<BTreeMap<String, String>> {
    let root_manifest = root.join(CARGO_MANIFEST_FILE);
    if !root_manifest.is_file() {
        return Ok(BTreeMap::new());
    }
    let content = fs::read_to_string(&root_manifest).map_err(|error| Error::InvalidPolicy {
        field: "cargo_workspace_manifest_read",
        reason: error.to_string(),
    })?;
    let Ok(document) = content.parse::<DocumentMut>() else {
        return Ok(BTreeMap::new());
    };
    let mut dependencies = Vec::new();
    let mut diagnostics = Vec::new();
    collect_workspace_dependency_table(
        &document,
        CARGO_MANIFEST_FILE,
        &mut diagnostics,
        &mut dependencies,
    );
    Ok(dependencies
        .into_iter()
        .map(|dependency| (dependency.name.value, dependency.current_version.value))
        .collect())
}

fn lockfile_path(root: &Path, manifest_path: &Path) -> Option<String> {
    let directory = manifest_path.parent()?;
    let candidate = directory.join(CARGO_LOCK_FILE);
    if !candidate.is_file() {
        return None;
    }

    Some(relative_path_text(root, &candidate))
}

fn relative_path_text(root: &Path, path: &Path) -> String {
    match path.strip_prefix(root) {
        Ok(relative) => relative.to_string_lossy().into_owned(),
        Err(_error) => path.to_string_lossy().into_owned(),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    use changebot_core::{BranchName, ForgeKind};

    use super::*;

    static NEXT_TEST_DIRECTORY_ID: AtomicU64 = AtomicU64::new(0);

    #[test]
    fn discovers_cargo_manifest_dependencies_and_lockfile() -> std::result::Result<(), String> {
        let root = create_test_directory("discovers_cargo_manifest_dependencies_and_lockfile")?;
        fs::write(
            root.join(CARGO_MANIFEST_FILE),
            r#"
[package]
name = "demo"
version = "0.1.0"

[dependencies]
serde = "1"
toml_edit = { version = "0.22", default-features = false }
local-only = { path = "../local-only" }

[workspace.dependencies]
snafu = "0.9"
workspace-local = { path = "../workspace-local" }

[dev-dependencies]
proptest = "1"
"#,
        )
        .map_err(|error| error.to_string())?;
        fs::write(root.join(CARGO_LOCK_FILE), "# lock\n").map_err(|error| error.to_string())?;

        let discovery = CargoManifestDiscovery::new(root.clone(), CargoDiscoveryLimits::standard())
            .map_err(|error| error.to_string())?;
        let observations = discovery.discover().map_err(|error| error.to_string())?;

        assert_eq!(observations.len(), 1);
        let Some(observation) = observations.first() else {
            return Err("missing manifest observation".to_owned());
        };
        assert_eq!(observation.ecosystem, Ecosystem::Cargo);
        assert_eq!(observation.manifest_path, CARGO_MANIFEST_FILE);
        assert_eq!(observation.lockfile_path.as_deref(), Some(CARGO_LOCK_FILE));
        assert_eq!(observation.dependencies.len(), 4);
        assert!(
            observation
                .dependencies
                .iter()
                .any(|dependency| dependency.name.value == "serde")
        );
        assert!(
            observation
                .dependencies
                .iter()
                .any(|dependency| dependency.name.value == "snafu"
                    && dependency.current_version.value == "0.9")
        );
        assert!(
            observation
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("local-only"))
        );

        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn workspace_inherited_dependencies_use_root_versions() -> std::result::Result<(), String> {
        let root = create_test_directory("workspace_inherited_dependencies_use_root_versions")?;
        fs::create_dir_all(root.join("crates/member")).map_err(|error| error.to_string())?;
        fs::write(
            root.join(CARGO_MANIFEST_FILE),
            r#"
[workspace]
members = ["crates/member"]

[workspace.dependencies]
snafu = "0.9"
"#,
        )
        .map_err(|error| error.to_string())?;
        fs::write(
            root.join("crates/member").join(CARGO_MANIFEST_FILE),
            r#"
[package]
name = "member"
version = "0.1.0"
edition = "2024"

[dependencies]
snafu = { workspace = true }
"#,
        )
        .map_err(|error| error.to_string())?;

        let discovery = CargoManifestDiscovery::new(root.clone(), CargoDiscoveryLimits::standard())
            .map_err(|error| error.to_string())?;
        let observations = discovery.discover().map_err(|error| error.to_string())?;
        let Some(member) = observations
            .iter()
            .find(|observation| observation.manifest_path == "crates/member/Cargo.toml")
        else {
            return Err("missing member observation".to_owned());
        };

        assert!(member.dependencies.iter().any(|dependency| {
            dependency.name.value == "snafu" && dependency.current_version.value == "0.9"
        }));
        assert!(member.diagnostics.is_empty());

        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn malformed_cargo_manifest_is_reported_as_diagnostic() -> std::result::Result<(), String> {
        let root = create_test_directory("malformed_cargo_manifest_is_reported_as_diagnostic")?;
        fs::write(
            root.join(CARGO_MANIFEST_FILE),
            "[dependencies\nserde = \"1\"\n",
        )
        .map_err(|error| error.to_string())?;

        let discovery = CargoManifestDiscovery::new(root.clone(), CargoDiscoveryLimits::standard())
            .map_err(|error| error.to_string())?;
        let observations = discovery.discover().map_err(|error| error.to_string())?;

        assert_eq!(observations.len(), 1);
        let Some(observation) = observations.first() else {
            return Err("missing malformed manifest observation".to_owned());
        };
        assert!(observation.dependencies.is_empty());
        assert_eq!(observation.diagnostics.len(), 1);
        let Some(diagnostic) = observation.diagnostics.first() else {
            return Err("missing parse diagnostic".to_owned());
        };
        assert!(
            diagnostic
                .message
                .contains("failed to parse Cargo manifest")
        );

        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn discovery_fails_closed_when_manifest_limit_is_exceeded() -> std::result::Result<(), String> {
        let root = create_test_directory("discovery_fails_closed_when_manifest_limit_is_exceeded")?;
        fs::write(
            root.join(CARGO_MANIFEST_FILE),
            "[package]\nname = \"root\"\nversion = \"0.1.0\"\n",
        )
        .map_err(|error| error.to_string())?;
        fs::create_dir_all(root.join("nested")).map_err(|error| error.to_string())?;
        fs::write(
            root.join("nested").join(CARGO_MANIFEST_FILE),
            "[package]\nname = \"nested\"\nversion = \"0.1.0\"\n",
        )
        .map_err(|error| error.to_string())?;

        let discovery = CargoManifestDiscovery::new(
            root.clone(),
            CargoDiscoveryLimits {
                max_depth: 4,
                max_manifests: 1,
            },
        )
        .map_err(|error| error.to_string())?;
        let result = discovery.discover();

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "cargo_manifest_count",
                ..
            })
        ));

        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn package_discovery_trait_returns_cargo_observations() -> std::result::Result<(), String> {
        let root = create_test_directory("package_discovery_trait_returns_cargo_observations")?;
        fs::write(
            root.join(CARGO_MANIFEST_FILE),
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n[dependencies]\nserde = \"1\"\n",
        )
        .map_err(|error| error.to_string())?;
        let discovery = CargoManifestDiscovery::new(root.clone(), CargoDiscoveryLimits::standard())
            .map_err(|error| error.to_string())?;
        let repository = RepositoryRef {
            forge: ForgeKind::PlainGit,
            owner: "local".to_owned(),
            name: "demo".to_owned(),
            default_branch: BranchName {
                value: "main".to_owned(),
            },
        };

        let observations =
            crate::shell::PackageDiscoveryClient::discover_manifests(&discovery, &repository)
                .map_err(|error| error.to_string())?;

        assert_eq!(observations.len(), 1);
        let Some(observation) = observations.first() else {
            return Err("missing trait observation".to_owned());
        };
        assert_eq!(observation.ecosystem, Ecosystem::Cargo);

        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    fn create_test_directory(name: &str) -> std::result::Result<PathBuf, String> {
        let id = NEXT_TEST_DIRECTORY_ID.fetch_add(1, Ordering::Relaxed);
        let root =
            std::env::temp_dir().join(format!("changebot-{name}-{}-{id}", std::process::id()));
        if root.exists() {
            fs::remove_dir_all(&root).map_err(|error| error.to_string())?;
        }
        fs::create_dir_all(&root).map_err(|error| error.to_string())?;
        Ok(root)
    }
}

use std::fs;
use std::path::{Path, PathBuf};

use changebot_core::{
    DependencyDeclaration, DependencyName, Ecosystem, Error, ManifestDiagnostic,
    ManifestObservation, RepositoryRef, Result, VersionText,
};
use serde_json::Value;

const NIX_FLAKE_MANIFEST_FILE: &str = "flake.nix";
const NIX_FLAKE_LOCK_FILE: &str = "flake.lock";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NixFlakeDiscovery {
    root: PathBuf,
    limits: NixFlakeDiscoveryLimits,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NixFlakeDiscoveryLimits {
    pub max_depth: u32,
    pub max_manifests: u32,
}

impl NixFlakeDiscovery {
    pub fn new(root: PathBuf, limits: NixFlakeDiscoveryLimits) -> Result<Self> {
        limits.validate()?;
        if !root.is_dir() {
            return Err(Error::InvalidPolicy {
                field: "nix_flake_discovery_root",
                reason: "repository root must be an existing directory".to_owned(),
            });
        }

        Ok(Self { root, limits })
    }

    pub fn discover(&self) -> Result<Vec<ManifestObservation>> {
        let mut manifest_paths = Vec::new();
        collect_nix_flake_manifests(&self.root, 0, self.limits, &mut manifest_paths)?;
        manifest_paths.sort();

        let mut observations = Vec::with_capacity(manifest_paths.len());
        for manifest_path in &manifest_paths {
            observations.push(parse_flake_observation(&self.root, manifest_path)?);
        }
        Ok(observations)
    }
}

impl crate::shell::PackageDiscoveryClient for NixFlakeDiscovery {
    fn discover_manifests(&self, _repository: &RepositoryRef) -> Result<Vec<ManifestObservation>> {
        self.discover()
    }
}

impl NixFlakeDiscoveryLimits {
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

fn collect_nix_flake_manifests(
    directory: &Path,
    depth: u32,
    limits: NixFlakeDiscoveryLimits,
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
            collect_nix_flake_manifests(
                entry_path,
                depth.saturating_add(1),
                limits,
                manifest_paths,
            )?;
            continue;
        }

        if !is_nix_flake_manifest(entry_path) {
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
                field: "nix_flake_manifest_count",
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
        field: "nix_flake_discovery_read_dir",
        reason: error.to_string(),
    })?;

    let mut entries = Vec::new();
    for entry in read_dir {
        let entry = entry.map_err(|error| Error::InvalidPolicy {
            field: "nix_flake_discovery_dir_entry",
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
    matches!(
        name,
        ".git" | ".direnv" | "target" | "node_modules" | "result"
    )
}

fn is_nix_flake_manifest(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name == NIX_FLAKE_MANIFEST_FILE)
}

fn parse_flake_observation(root: &Path, manifest_path: &Path) -> Result<ManifestObservation> {
    let manifest_path_text = relative_path_text(root, manifest_path);
    let lockfile_path = lockfile_path(root, manifest_path);
    let mut diagnostics = Vec::new();
    let dependencies = match lockfile_path.as_ref() {
        Some(lockfile) => parse_lock_dependencies(root, lockfile, &mut diagnostics)?,
        None => {
            diagnostics.push(ManifestDiagnostic {
                manifest_path: manifest_path_text.clone(),
                message: "Nix flake manifest does not have a sibling flake.lock".to_owned(),
            });
            Vec::new()
        }
    };

    Ok(ManifestObservation {
        ecosystem: Ecosystem::Nix,
        manifest_path: manifest_path_text,
        lockfile_path: lockfile_path.map(|path| relative_path_text(root, &path)),
        dependencies,
        diagnostics,
    })
}

fn parse_lock_dependencies(
    root: &Path,
    lockfile_path: &Path,
    diagnostics: &mut Vec<ManifestDiagnostic>,
) -> Result<Vec<DependencyDeclaration>> {
    let lockfile_path_text = relative_path_text(root, lockfile_path);
    let content = fs::read_to_string(lockfile_path).map_err(|error| Error::InvalidPolicy {
        field: "nix_flake_lock_read",
        reason: error.to_string(),
    })?;
    let document = match serde_json::from_str::<Value>(&content) {
        Ok(value) => value,
        Err(error) => {
            diagnostics.push(ManifestDiagnostic {
                manifest_path: lockfile_path_text,
                message: format!("failed to parse Nix flake lockfile: {error}"),
            });
            return Ok(Vec::new());
        }
    };
    let Some(nodes) = document.get("nodes").and_then(Value::as_object) else {
        diagnostics.push(ManifestDiagnostic {
            manifest_path: lockfile_path_text,
            message: "Nix flake lockfile does not contain an object `nodes` field".to_owned(),
        });
        return Ok(Vec::new());
    };

    let mut dependencies = Vec::new();
    for (name, node) in nodes {
        if name == "root" {
            continue;
        }
        match locked_version_text(node) {
            Some(version) => dependencies.push(DependencyDeclaration {
                name: DependencyName {
                    value: name.to_owned(),
                },
                current_version: VersionText { value: version },
            }),
            None => diagnostics.push(ManifestDiagnostic {
                manifest_path: lockfile_path_text.clone(),
                message: format!("flake input `{name}` does not expose locked revision metadata"),
            }),
        }
    }
    dependencies.sort_by(|left, right| left.name.value.cmp(&right.name.value));
    Ok(dependencies)
}

fn locked_version_text(node: &Value) -> Option<String> {
    let locked = node.get("locked")?;
    if let Some(rev) = locked.get("rev").and_then(Value::as_str) {
        return Some(rev.to_owned());
    }
    if let Some(reference) = locked.get("ref").and_then(Value::as_str) {
        return Some(reference.to_owned());
    }
    if let Some(last_modified) = locked.get("lastModified").and_then(Value::as_u64) {
        return Some(last_modified.to_string());
    }
    locked
        .get("narHash")
        .and_then(Value::as_str)
        .map(str::to_owned)
}

fn lockfile_path(root: &Path, manifest_path: &Path) -> Option<PathBuf> {
    let directory = manifest_path.parent()?;
    let candidate = directory.join(NIX_FLAKE_LOCK_FILE);
    if !candidate.is_file() {
        return None;
    }
    if candidate.strip_prefix(root).is_err() {
        return None;
    }
    Some(candidate)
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
    fn discovers_nix_flake_inputs_and_lockfile() -> std::result::Result<(), String> {
        let root = create_test_directory("discovers_nix_flake_inputs_and_lockfile")?;
        fs::write(root.join(NIX_FLAKE_MANIFEST_FILE), "{ inputs, ... }: {}\n")
            .map_err(|error| error.to_string())?;
        fs::write(
            root.join(NIX_FLAKE_LOCK_FILE),
            r#"{
  "nodes": {
    "root": { "inputs": { "nixpkgs": "nixpkgs" } },
    "flake-utils": { "locked": { "lastModified": 1700000000, "narHash": "sha256-demo" } },
    "nixpkgs": { "locked": { "rev": "0123456789abcdef0123456789abcdef01234567" } }
  },
  "root": "root",
  "version": 7
}
"#,
        )
        .map_err(|error| error.to_string())?;

        let discovery = NixFlakeDiscovery::new(root.clone(), NixFlakeDiscoveryLimits::standard())
            .map_err(|error| error.to_string())?;
        let observations = discovery.discover().map_err(|error| error.to_string())?;

        assert_eq!(observations.len(), 1);
        let Some(observation) = observations.first() else {
            return Err("missing flake observation".to_owned());
        };
        assert_eq!(observation.ecosystem, Ecosystem::Nix);
        assert_eq!(observation.manifest_path, NIX_FLAKE_MANIFEST_FILE);
        assert_eq!(
            observation.lockfile_path.as_deref(),
            Some(NIX_FLAKE_LOCK_FILE)
        );
        assert_eq!(observation.dependencies.len(), 2);
        assert!(
            observation
                .dependencies
                .iter()
                .any(|dependency| dependency.name.value == "nixpkgs"
                    && dependency.current_version.value
                        == "0123456789abcdef0123456789abcdef01234567")
        );
        assert!(observation.diagnostics.is_empty());

        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn malformed_flake_lock_is_reported_as_diagnostic() -> std::result::Result<(), String> {
        let root = create_test_directory("malformed_flake_lock_is_reported_as_diagnostic")?;
        fs::write(root.join(NIX_FLAKE_MANIFEST_FILE), "{}\n").map_err(|error| error.to_string())?;
        fs::write(root.join(NIX_FLAKE_LOCK_FILE), "{ not json\n")
            .map_err(|error| error.to_string())?;

        let discovery = NixFlakeDiscovery::new(root.clone(), NixFlakeDiscoveryLimits::standard())
            .map_err(|error| error.to_string())?;
        let observations = discovery.discover().map_err(|error| error.to_string())?;

        assert_eq!(observations.len(), 1);
        let Some(observation) = observations.first() else {
            return Err("missing malformed lock observation".to_owned());
        };
        assert!(observation.dependencies.is_empty());
        assert!(observation.diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("failed to parse Nix flake lockfile")
        }));

        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn discovery_fails_closed_when_flake_limit_is_exceeded() -> std::result::Result<(), String> {
        let root = create_test_directory("discovery_fails_closed_when_flake_limit_is_exceeded")?;
        fs::write(root.join(NIX_FLAKE_MANIFEST_FILE), "{}\n").map_err(|error| error.to_string())?;
        fs::create_dir_all(root.join("nested")).map_err(|error| error.to_string())?;
        fs::write(root.join("nested").join(NIX_FLAKE_MANIFEST_FILE), "{}\n")
            .map_err(|error| error.to_string())?;

        let discovery = NixFlakeDiscovery::new(
            root.clone(),
            NixFlakeDiscoveryLimits {
                max_depth: 4,
                max_manifests: 1,
            },
        )
        .map_err(|error| error.to_string())?;
        let result = discovery.discover();

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "nix_flake_manifest_count",
                ..
            })
        ));

        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn package_discovery_trait_returns_nix_observations() -> std::result::Result<(), String> {
        let root = create_test_directory("package_discovery_trait_returns_nix_observations")?;
        fs::write(root.join(NIX_FLAKE_MANIFEST_FILE), "{}\n").map_err(|error| error.to_string())?;
        let discovery = NixFlakeDiscovery::new(root.clone(), NixFlakeDiscoveryLimits::standard())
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
            return Err("missing Nix observation".to_owned());
        };
        assert_eq!(observation.ecosystem, Ecosystem::Nix);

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

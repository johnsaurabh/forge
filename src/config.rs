//! Parses and validates `Forge.toml` into typed config structs.

use std::{collections::HashMap, fs, path::Path};

use anyhow::{Context, Result};
use serde::Deserialize;

/// The top-level structure of a `Forge.toml` file.
#[derive(Debug, Deserialize)]
pub struct ForgeConfig {
    /// All build targets, keyed by target name.
    pub targets: HashMap<String, Target>,
}

/// A single build target definition.
#[derive(Debug, Deserialize, Clone)]
pub struct Target {
    /// Ordered list of shell commands to execute.
    pub commands: Vec<String>,
    /// Glob patterns for input files used in staleness checks.
    #[serde(default)]
    pub inputs: Vec<String>,
    /// Names of targets that must complete before this one runs.
    #[serde(default)]
    pub dependencies: Vec<String>,
}

impl ForgeConfig {
    /// Load and parse a `Forge.toml` from the given path.
    pub fn load(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        let config: ForgeConfig = toml::from_str(&content)
            .with_context(|| format!("invalid Forge.toml at {}", path.display()))?;
        config.validate()?;
        Ok(config)
    }

    /// Validate cross-references: every declared dependency must name a known target.
    fn validate(&self) -> Result<()> {
        for (name, target) in &self.targets {
            for dep in &target.dependencies {
                if !self.targets.contains_key(dep.as_str()) {
                    anyhow::bail!(
                        "target `{name}` depends on `{dep}`, but `{dep}` is not defined"
                    );
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    fn write_toml(content: &str) -> NamedTempFile {
        let mut f = NamedTempFile::new().unwrap();
        f.write_all(content.as_bytes()).unwrap();
        f
    }

    #[test]
    fn parses_valid_config() {
        let f = write_toml(r#"
            [targets.compile]
            commands = ["cargo build"]
            inputs   = ["src/**/*.rs"]
        "#);
        let cfg = ForgeConfig::load(f.path()).unwrap();
        assert!(cfg.targets.contains_key("compile"));
    }

    #[test]
    fn rejects_missing_dependency() {
        let f = write_toml(r#"
            [targets.test]
            commands     = ["cargo test"]
            dependencies = ["compile"]
        "#);
        assert!(ForgeConfig::load(f.path()).is_err());
    }
}

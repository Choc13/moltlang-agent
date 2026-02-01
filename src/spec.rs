//! Specification management for Molt language

use crate::design::DesignPhase;
use anyhow::{Context, Result};
use std::path::PathBuf;
use tracing::info;

/// Manages Molt language specifications
pub struct SpecificationManager {
    spec_dir: PathBuf,
}

impl SpecificationManager {
    pub fn new(spec_dir: PathBuf) -> Self {
        Self { spec_dir }
    }

    /// Load a specification from a file
    pub fn load(&self, path: &str) -> Result<String> {
        let full_path = if path.starts_with('/') {
            PathBuf::from(path)
        } else {
            self.spec_dir.join(path)
        };

        std::fs::read_to_string(&full_path)
            .with_context(|| format!("Failed to load specification from {}", full_path.display()))
    }

    /// Load the most recent specification
    pub fn load_latest(&self) -> Result<String> {
        let specs = self.list_specs()?;
        let latest = specs
            .last()
            .context("No specifications found")?;

        self.load(latest)
    }

    /// List all specification files
    pub fn list_specs(&self) -> Result<Vec<String>> {
        if !self.spec_dir.exists() {
            return Ok(Vec::new());
        }

        let mut specs: Vec<_> = std::fs::read_dir(&self.spec_dir)?
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.path()
                    .extension()
                    .map(|ext| ext == "md")
                    .unwrap_or(false)
            })
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();

        specs.sort();
        Ok(specs)
    }

    /// Save a design session output
    pub fn save_session(&self, phase: &DesignPhase, content: &str) -> Result<String> {
        std::fs::create_dir_all(&self.spec_dir)?;

        let timestamp = chrono_lite_timestamp();
        let phase_name = match phase {
            DesignPhase::Overview => "overview",
            DesignPhase::Syntax => "syntax",
            DesignPhase::TypeSystem => "types",
            DesignPhase::MemoryModel => "memory",
            DesignPhase::Concurrency => "concurrency",
        };

        let filename = format!("{}_{}.md", timestamp, phase_name);
        let path = self.spec_dir.join(&filename);

        let full_content = format!(
            "# Molt Language Specification: {:?}\n\nGenerated: {}\n\n---\n\n{}",
            phase, timestamp, content
        );

        std::fs::write(&path, full_content)
            .with_context(|| format!("Failed to save specification to {}", path.display()))?;

        info!("Saved specification to {}", path.display());
        Ok(filename)
    }

    /// Save an iteration
    pub fn save_iteration(&self, content: &str) -> Result<String> {
        std::fs::create_dir_all(&self.spec_dir)?;

        let timestamp = chrono_lite_timestamp();
        let filename = format!("{}_iteration.md", timestamp);
        let path = self.spec_dir.join(&filename);

        let full_content = format!(
            "# Molt Language Specification: Iteration\n\nGenerated: {}\n\n---\n\n{}",
            timestamp, content
        );

        std::fs::write(&path, full_content)?;

        info!("Saved iteration to {}", path.display());
        Ok(filename)
    }

    /// Save research findings
    pub fn save_research(&self, content: &str) -> Result<String> {
        std::fs::create_dir_all(&self.spec_dir)?;

        let timestamp = chrono_lite_timestamp();
        let filename = format!("{}_research.md", timestamp);
        let path = self.spec_dir.join(&filename);

        let full_content = format!(
            "# Molt Language Research\n\nGenerated: {}\n\n---\n\n{}",
            timestamp, content
        );

        std::fs::write(&path, full_content)?;

        info!("Saved research to {}", path.display());
        Ok(filename)
    }

    /// Consolidate all specifications into a single document
    pub fn consolidate(&self) -> Result<String> {
        let specs = self.list_specs()?;
        let mut consolidated = String::from("# Molt Language Specification (Consolidated)\n\n");

        for spec_file in specs {
            let content = self.load(&spec_file)?;
            consolidated.push_str(&format!("\n---\n\n## From: {}\n\n{}\n", spec_file, content));
        }

        Ok(consolidated)
    }
}

/// Simple timestamp without chrono dependency
fn chrono_lite_timestamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};

    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();

    let secs = duration.as_secs();

    // Convert to rough date-time
    let days = secs / 86400;
    let years_since_1970 = days / 365;
    let year = 1970 + years_since_1970;

    let remaining_days = days % 365;
    let month = (remaining_days / 30) + 1;
    let day = (remaining_days % 30) + 1;

    let day_secs = secs % 86400;
    let hour = day_secs / 3600;
    let minute = (day_secs % 3600) / 60;
    let second = day_secs % 60;

    format!(
        "{:04}{:02}{:02}_{:02}{:02}{:02}",
        year, month, day, hour, minute, second
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_save_and_load() {
        let dir = tempdir().unwrap();
        let manager = SpecificationManager::new(dir.path().to_path_buf());

        let filename = manager.save_session(&DesignPhase::Syntax, "test content").unwrap();
        let loaded = manager.load(&filename).unwrap();

        assert!(loaded.contains("test content"));
    }

    #[test]
    fn test_list_specs() {
        let dir = tempdir().unwrap();
        let manager = SpecificationManager::new(dir.path().to_path_buf());

        // Create some test files
        fs::write(dir.path().join("spec1.md"), "content1").unwrap();
        fs::write(dir.path().join("spec2.md"), "content2").unwrap();
        fs::write(dir.path().join("not_md.txt"), "content3").unwrap();

        let specs = manager.list_specs().unwrap();
        assert_eq!(specs.len(), 2);
        assert!(specs.contains(&"spec1.md".to_string()));
        assert!(specs.contains(&"spec2.md".to_string()));
    }
}

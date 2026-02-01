//! Core Molt language design agent

use crate::api::ClaudeClient;
use crate::config::Config;
use crate::design::{DesignPhase, LanguageDesigner};
use crate::spec::SpecificationManager;
use anyhow::Result;
use std::io::{self, Write};
use tracing::info;

/// The Molt language design agent
pub struct MoltAgent {
    config: Config,
    client: ClaudeClient,
    designer: LanguageDesigner,
    spec_manager: SpecificationManager,
}

impl MoltAgent {
    /// Create a new Molt agent
    pub async fn new(config: Config) -> Result<Self> {
        config.ensure_dirs()?;

        let client = ClaudeClient::new(
            config.api_key.clone(),
            config.model.clone(),
            config.max_tokens,
        );

        let designer = LanguageDesigner::new();
        let spec_manager = SpecificationManager::new(config.spec_dir.clone());

        Ok(Self {
            config,
            client,
            designer,
            spec_manager,
        })
    }

    /// Start a language design session
    pub async fn design_session(&mut self, focus: &str, continue_from: Option<&str>) -> Result<()> {
        info!("Starting design session for Molt language");

        let phase = match focus {
            "syntax" => DesignPhase::Syntax,
            "types" => DesignPhase::TypeSystem,
            "memory" => DesignPhase::MemoryModel,
            "concurrency" => DesignPhase::Concurrency,
            _ => DesignPhase::Overview,
        };

        // Load existing spec if continuing
        let existing_spec = if let Some(path) = continue_from {
            Some(self.spec_manager.load(path)?)
        } else {
            self.spec_manager.load_latest().ok()
        };

        let system_prompt = self.designer.system_prompt(&phase);
        let user_prompt = self.designer.design_prompt(&phase, existing_spec.as_deref());

        println!("\n{}", "=".repeat(60));
        println!("MOLT LANGUAGE DESIGN SESSION");
        println!("Focus: {:?}", phase);
        println!("{}\n", "=".repeat(60));

        let response = self.client.send(&system_prompt, &user_prompt).await?;

        println!("{}\n", response);

        // Save the output
        let filename = self.spec_manager.save_session(&phase, &response)?;
        info!("Session saved to: {}", filename);

        // Ask if user wants to continue iterating
        self.prompt_continue(&phase, &response).await?;

        Ok(())
    }

    /// Iterate on an existing specification
    pub async fn iterate_spec(&mut self, spec_path: &str, feedback: Option<&str>) -> Result<()> {
        let spec_content = self.spec_manager.load(spec_path)?;

        let system_prompt = self.designer.iteration_system_prompt();
        let user_prompt = self.designer.iteration_prompt(&spec_content, feedback);

        println!("\n{}", "=".repeat(60));
        println!("MOLT SPECIFICATION ITERATION");
        println!("{}\n", "=".repeat(60));

        let response = self.client.send(&system_prompt, &user_prompt).await?;

        println!("{}\n", response);

        // Save the iteration
        let filename = self.spec_manager.save_iteration(&response)?;
        info!("Iteration saved to: {}", filename);

        Ok(())
    }

    /// Generate implementation artifacts
    pub async fn generate(&mut self, target: &str) -> Result<()> {
        let spec = self.spec_manager.load_latest()?;

        let system_prompt = self.designer.generation_system_prompt();
        let user_prompt = self.designer.generation_prompt(&spec, target);

        println!("\n{}", "=".repeat(60));
        println!("MOLT CODE GENERATION: {}", target.to_uppercase());
        println!("{}\n", "=".repeat(60));

        let response = self.client.send(&system_prompt, &user_prompt).await?;

        println!("{}\n", response);

        // Extract and save generated code
        self.save_generated_code(target, &response)?;

        Ok(())
    }

    /// Research and compare with other languages
    pub async fn research(&mut self, languages: &[String]) -> Result<()> {
        let system_prompt = self.designer.research_system_prompt();
        let user_prompt = self.designer.research_prompt(languages);

        println!("\n{}", "=".repeat(60));
        println!("MOLT LANGUAGE RESEARCH");
        println!("Comparing: {:?}", languages);
        println!("{}\n", "=".repeat(60));

        let response = self.client.send(&system_prompt, &user_prompt).await?;

        println!("{}\n", response);

        // Save research findings
        let filename = self.spec_manager.save_research(&response)?;
        info!("Research saved to: {}", filename);

        Ok(())
    }

    /// Run an interactive design session
    pub async fn interactive_session(&mut self) -> Result<()> {
        println!("\n{}", "=".repeat(60));
        println!("MOLT INTERACTIVE DESIGN SESSION");
        println!("Type 'quit' to exit, 'save' to save current state");
        println!("{}\n", "=".repeat(60));

        let mut conversation: Vec<(String, String)> = Vec::new();
        let system_prompt = self.designer.interactive_system_prompt();

        // Initial context
        if let Ok(spec) = self.spec_manager.load_latest() {
            conversation.push((
                "user".to_string(),
                format!("Here is the current Molt specification:\n\n{}", spec),
            ));
            conversation.push((
                "assistant".to_string(),
                "I've reviewed the current Molt specification. How would you like to proceed with the design?".to_string(),
            ));
        }

        loop {
            print!("\nYou: ");
            io::stdout().flush()?;

            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            let input = input.trim();

            if input.eq_ignore_ascii_case("quit") {
                println!("Ending session.");
                break;
            }

            if input.eq_ignore_ascii_case("save") {
                let full_conversation = conversation
                    .iter()
                    .map(|(role, content)| format!("## {}\n{}\n", role, content))
                    .collect::<Vec<_>>()
                    .join("\n");
                let filename = self.spec_manager.save_session(&DesignPhase::Overview, &full_conversation)?;
                println!("Session saved to: {}", filename);
                continue;
            }

            conversation.push(("user".to_string(), input.to_string()));

            let response = self
                .client
                .conversation(&system_prompt, conversation.clone())
                .await?;

            println!("\nMolt Agent: {}", response);

            conversation.push(("assistant".to_string(), response));
        }

        Ok(())
    }

    /// Show current specification status
    pub async fn show_status(&self) -> Result<()> {
        println!("\n{}", "=".repeat(60));
        println!("MOLT LANGUAGE STATUS");
        println!("{}\n", "=".repeat(60));

        let specs = self.spec_manager.list_specs()?;

        if specs.is_empty() {
            println!("No specifications found.");
            println!("\nTo start designing Molt, run:");
            println!("  molt-agent design");
        } else {
            println!("Specifications ({}):", specs.len());
            for spec in &specs {
                println!("  - {}", spec);
            }

            if let Ok(latest) = self.spec_manager.load_latest() {
                println!("\n--- Latest Specification Preview ---");
                let preview: String = latest.chars().take(500).collect();
                println!("{}", preview);
                if latest.len() > 500 {
                    println!("...\n[truncated]");
                }
            }
        }

        let generated = self.list_generated()?;
        if !generated.is_empty() {
            println!("\nGenerated Artifacts ({}):", generated.len());
            for file in &generated {
                println!("  - {}", file);
            }
        }

        Ok(())
    }

    async fn prompt_continue(&mut self, phase: &DesignPhase, previous: &str) -> Result<()> {
        print!("\nContinue iterating? [y/N]: ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        if input.trim().eq_ignore_ascii_case("y") {
            print!("Feedback or direction (or press Enter to continue): ");
            io::stdout().flush()?;

            let mut feedback = String::new();
            io::stdin().read_line(&mut feedback)?;
            let feedback = feedback.trim();

            let feedback_opt = if feedback.is_empty() {
                None
            } else {
                Some(feedback)
            };

            let system_prompt = self.designer.iteration_system_prompt();
            let user_prompt = self.designer.iteration_prompt(previous, feedback_opt);

            let response = self.client.send(&system_prompt, &user_prompt).await?;
            println!("\n{}\n", response);

            let filename = self.spec_manager.save_session(phase, &response)?;
            info!("Iteration saved to: {}", filename);

            // Recursively ask to continue
            Box::pin(self.prompt_continue(phase, &response)).await?;
        }

        Ok(())
    }

    fn save_generated_code(&self, target: &str, response: &str) -> Result<()> {
        // Extract code blocks and save them
        let gen_dir = &self.config.gen_dir;

        // Simple code block extraction
        let mut in_code_block = false;
        let mut current_block = String::new();
        let mut block_lang = String::new();
        let mut block_count = 0;

        for line in response.lines() {
            if line.starts_with("```") {
                if in_code_block {
                    // End of block
                    if !current_block.is_empty() {
                        let ext = match block_lang.as_str() {
                            "rust" => "rs",
                            "molt" => "molt",
                            _ => "txt",
                        };
                        let filename = gen_dir.join(format!("{}_{}.{}", target, block_count, ext));
                        std::fs::write(&filename, &current_block)?;
                        info!("Generated: {}", filename.display());
                        block_count += 1;
                    }
                    current_block.clear();
                    in_code_block = false;
                } else {
                    // Start of block
                    block_lang = line.trim_start_matches("```").trim().to_string();
                    in_code_block = true;
                }
            } else if in_code_block {
                current_block.push_str(line);
                current_block.push('\n');
            }
        }

        Ok(())
    }

    fn list_generated(&self) -> Result<Vec<String>> {
        let mut files = Vec::new();
        if self.config.gen_dir.exists() {
            for entry in std::fs::read_dir(&self.config.gen_dir)? {
                let entry = entry?;
                files.push(entry.file_name().to_string_lossy().to_string());
            }
        }
        files.sort();
        Ok(files)
    }
}

use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::Colorize;
use std::process::Command;

#[derive(Parser, Debug)]
pub struct TaskCommand {
    #[command(subcommand)]
    pub command: TaskSubcommand,
}

#[derive(Subcommand, Debug)]
pub enum TaskSubcommand {
    /// Run a task
    Run {
        /// Task name
        name: String,
        /// Task arguments
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },
    /// List available tasks
    List,
}

impl TaskCommand {
    pub async fn execute(&self) -> Result<()> {
        match &self.command {
            TaskSubcommand::Run { name, args } => self.run_task(name, args).await,
            TaskSubcommand::List => self.list_tasks().await,
        }
    }

    async fn run_task(&self, name: &str, args: &[String]) -> Result<()> {
        println!("{} Running task: {}", "→".cyan(), name.yellow());
        
        if !args.is_empty() {
            println!(
                "{} Arguments: {}",
                "  ".dimmed(),
                args.join(" ").dimmed()
            );
        }

        // Check if Cargo.toml exists
        if !std::path::Path::new("Cargo.toml").exists() {
            anyhow::bail!("No Cargo.toml found. Make sure you're in a Tenon project directory.");
        }

        // Run the project with task arguments
        // The project's main.rs needs to handle the --task flag
        let mut cmd = Command::new("cargo");
        cmd.args(["run", "--", "--task", name]);
        
        // Add task arguments
        for arg in args {
            cmd.arg(arg);
        }

        let status = cmd.status()?;

        if status.success() {
            println!("{} Task completed successfully", "✓".green());
        } else {
            anyhow::bail!("Task failed with exit code: {}", status.code().unwrap_or(-1));
        }

        Ok(())
    }

    async fn list_tasks(&self) -> Result<()> {
        println!("{} Available tasks:", "→".cyan());
        
        // Check for src/tasks directory
        let tasks_dir = std::path::Path::new("src/tasks");
        if !tasks_dir.exists() {
            println!("{} No tasks directory found (src/tasks/)", "ℹ".yellow());
            println!("{} Create a task: tenon generate task <name>", "  ".dimmed());
            return Ok(());
        }

        let mut found = false;
        for entry in std::fs::read_dir(tasks_dir)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.extension().is_some_and(|ext| ext == "rs") 
                && path.file_name() != Some(std::ffi::OsStr::new("mod.rs")) 
            {
                let task_name = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("unknown");
                
                println!("  {} {}", "•".dimmed(), task_name.cyan());
                found = true;
            }
        }

        if !found {
            println!("{} No tasks found", "ℹ".yellow());
            println!("{} Create a task: tenon generate task <name>", "  ".dimmed());
        } else {
            println!();
            println!("{} Run a task: tenon task run <name>", "ℹ".dimmed());
        }

        Ok(())
    }
}
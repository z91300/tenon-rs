use anyhow::Result;
use clap::Parser;
use colored::Colorize;
use std::process::Command;

#[derive(Parser, Debug)]
pub struct StartCommand {
    /// Port to listen on
    #[arg(short, long)]
    pub port: Option<u16>,
}

impl StartCommand {
    pub async fn execute(&self) -> Result<()> {
        println!("{} Starting development server...", "✓".green());
        
        let mut cmd = Command::new("cargo");
        cmd.args(["run"]).current_dir(".");
        
        // 设置端口环境变量（如果指定）
        if let Some(port) = self.port {
            cmd.env("TENON__SERVER__PORT", port.to_string());
        }
        
        let status = cmd.status()?;
        
        if status.success() {
            println!("{} Server stopped", "ℹ".yellow());
        } else {
            anyhow::bail!("Server exited with status: {}", status);
        }
        
        Ok(())
    }
}
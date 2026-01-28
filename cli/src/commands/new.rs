use crate::templates::DbProvider;
use crate::templates::ProjectTemplate;
use anyhow::Result;
use clap::Parser;

#[derive(Parser, Debug)]
pub struct NewCommand {
    /// Project name
    pub name: String,

    /// Database provider (postgres, mysql, sqlite)
    #[clap(long, default_value = "postgres")]
    pub db: DbProvider,
}

impl NewCommand {
    pub async fn execute(&self) -> Result<()> {
        let mut template = ProjectTemplate::new(self.name.clone(), self.db.clone())?;
        template.create()?;
        Ok(())
    }
}

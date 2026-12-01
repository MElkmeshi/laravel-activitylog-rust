use crate::{Activity, ActivityRecord, ModelActivityLog};
use laravel::console::{Command, Console, clap};
use std::marker::PhantomData;

/// Delete old activities using the selected model's retention policy.
#[derive(Debug, clap::Parser)]
#[command(name = "activitylog:clean")]
pub struct CleanActivityLog<M: ActivityRecord = Activity> {
    log: Option<String>,
    #[arg(long)]
    days: Option<u32>,
    #[arg(long)]
    force: bool,
    #[arg(skip)]
    model: PhantomData<M>,
}

impl<M: ActivityRecord> Command for CleanActivityLog<M> {
    async fn handle(self, console: &mut Console) -> laravel::Result<u8> {
        if laravel::config::config().app.env.as_str() == "production" && !self.force {
            console.error("Use --force to clean the activity log in production.");
            return Ok(1);
        }
        let logger = laravel::resolve::<ModelActivityLog<M>>().await?;
        let count = logger
            .clean(
                self.days.unwrap_or(logger.config().clean_after_days),
                self.log.as_deref(),
            )
            .await?;
        console.info(format!("Deleted {count} record(s) from the activity log."));
        Ok(0)
    }
}

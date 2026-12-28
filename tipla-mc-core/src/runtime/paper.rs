use crate::runtime::ServerRuntime;

pub struct PaperRuntime {}
impl ServerRuntime for PaperRuntime {
    async fn install_paper() -> anyhow::Result<()> {
        tracing::info!("INSTALL PAPER");
        Ok(())
    }
}

use shuttle_docker::{Docker, IntoService};
use std::path::PathBuf;

#[shuttle_runtime::main]
async fn docker() -> Result<impl IntoService, shuttle_runtime::Error> {
    // Create a Docker service from the Dockerfile in the current directory
    let service = Docker::builder()
        .build(PathBuf::from("."))
        .await?;

    Ok(service.into_service())
}
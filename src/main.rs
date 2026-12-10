use color_eyre::Result;

mod adb;
mod app_config;
mod mqtt;

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;

    let (mqtt_config, adb_config) = app_config::read_config()?;

    let mqtt_client = mqtt::init(&mqtt_config).await?;
    adb::init(mqtt_client, adb_config);

    // As PID 1 in a container, SIGTERM has no default action, so handle it too.
    let mut sigterm = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    tokio::select! {
        r = tokio::signal::ctrl_c() => r?,
        _ = sigterm.recv() => {}
    }

    Ok(())
}

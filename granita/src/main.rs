use wayland_client::Connection;

fn main() -> anyhow::Result<()> {
    env_logger::init();

    let connection = Connection::connect_to_env()?;
    granita_core::main(connection);

    Ok(())
}

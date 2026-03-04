use tokio::net::TcpListener;

mod server;

pub static HOST: &str = "arch";
pub static PORT: &str = "9999";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind(format!("{HOST}:{PORT}")).await?;
    println!("Async server listening on port {PORT}");

    while let Ok((stream, addr)) = listener.accept().await {
        println!("New connection from: {}", addr);

        // Spawn a new task for each connection
        tokio::spawn(async move {
            if let Err(e) = server::handle_async_client(stream).await {
                eprintln!("Error handling client {}: {}", addr, e);
            }
        });
    }
    Ok(())
}

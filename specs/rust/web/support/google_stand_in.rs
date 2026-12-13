//! Yet to be ported from `specs/web/support/googleStandIn.ts`. Until it is, the stand-in answers
//! nothing, at an address of its own, so that the site is told where Google is and never reaches
//! the real one.
use tokio::net::TcpListener;

/// Starts the stand-in for Google and answers where it listens, with no slash after.
///
/// # Panics
///
/// Where this machine gives no port to listen on.
pub async fn start() -> String {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("a port for the stand-in for Google");
    let address = listener.local_addr().expect("its address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, axum::Router::new()).await;
    });
    format!("http://{address}")
}

/// Stops the stand-in, where it was started.
#[allow(clippy::unused_async)]
pub async fn stop() {}

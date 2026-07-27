
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;

use tokio::net::TcpStream;
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::protocol::Message;
use tokio_tungstenite::accept_async;
use futures_util::{StreamExt, SinkExt};

mod camera;
mod window;

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:9001").await.unwrap();
    let current_connections = Arc::new(AtomicI32::new(0));
    camera::take_picture_and_store();
    
    tokio::spawn(async move {
        match window::win_main() {
            Ok(v) => println!("Window main exited with: {v:?}"),
            Err(e) => println!("Window main exited with: {e:?}")
        };
    });

    while let Ok((stream, _)) = listener.accept().await {
        let count = current_connections.fetch_add(1, Ordering::SeqCst) + 1;
        println!("The new connection count is now: {count}");
        let counter = Arc::clone(&current_connections);
        tokio::spawn(async move {
            handle_connection(stream, count).await;
            let count = counter.fetch_sub(1, Ordering::SeqCst) - 1;
            println!("The new connection count is now: {count}");
        });
    }
}

async fn handle_connection(stream: TcpStream, current_connections:i32) {
    if current_connections > 1 {
        println!("Rejecting connection due to: Too many clients");
        return;
    }
    let ws_stream = accept_async(stream).await.unwrap();
    let (mut sender, mut receiver) = ws_stream.split();

    while let Some(msg) = receiver.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                println!("We received this message: {text}");
                sender.send(Message::Text(text)).await.unwrap();
            }
            _ => {}
        }
    }
}


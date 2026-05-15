use futures_util::sink::SinkExt;
use futures_util::stream::StreamExt;
use http::Uri;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio_websockets::{ClientBuilder, Message};

#[tokio::main]
async fn main() -> Result<(), tokio_websockets::Error> {
    let (ws_stream, _) = ClientBuilder::from_uri(Uri::from_static("ws://127.0.0.1:8080"))
        .connect()
        .await?;

    let stdin = tokio::io::stdin();
    let mut stdin = BufReader::new(stdin).lines();

    let (mut ws_sender, mut ws_receiver) = ws_stream.split();

    println!("Connected to chat server.");
    println!("Type a message and press Enter to send it.");

    loop {
        tokio::select! {
            line = stdin.next_line() => {
                let line = line.expect("Failed to read from stdin");

                match line {
                    Some(text) => {
                        ws_sender.send(Message::text(text)).await?;
                    }
                    None => {
                        break;
                    }
                }
            }

            incoming_message = ws_receiver.next() => {
                match incoming_message {
                    Some(Ok(message)) => {
                        if let Some(text) = message.as_text() {
                            println!("{text}");
                        }
                    }
                    Some(Err(error)) => {
                        return Err(error);
                    }
                    None => {
                        println!("Server disconnected");
                        break;
                    }
                }
            }
        }
    }

    Ok(())
}

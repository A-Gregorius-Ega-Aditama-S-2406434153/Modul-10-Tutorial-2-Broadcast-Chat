# Module 10 - Asynchronous Programming

## Tutorial 2: Broadcast Chat

### 2.1. Original Code of Broadcast Chat

#### Running One Server and Three Clients

First, run the server in one terminal:

```bash
cargo run --bin server
```

The server will start listening on port `8080`.

![Server after clients connect](assets/tutorial-2-1-server-three-clients-connected.png)

The screenshot above shows the server after it has accepted three client
connections. Each `New connection from ...` line is printed when one client
successfully connects to the server.

After the server is running, open three other terminals. In each terminal, run
one client:

```bash
cargo run --bin client
```

Each client connects to the WebSocket server at `ws://127.0.0.1:8080`. In this
experiment, I ran one server and three clients at the same time.

Client 1:

![Client 1 connected](assets/tutorial-2-1-client-1-connected.png)

Client 2:

![Client 2 connected](assets/tutorial-2-1-client-2-connected.png)

Client 3:

![Client 3 connected](assets/tutorial-2-1-client-3-connected.png)

#### What Happens When Text Is Typed

When a client is started, it connects to the chat server and waits for input
from the terminal. The user can type a message and press Enter to send it.

![Client sends chat](assets/tutorial-2-1-client-sends-message.png)

When text is typed in any of the three clients, the server receives the message,
prints the sender address and message content, then sends the message into a
broadcast channel. Every connected client has a receiver subscribed to that
broadcast channel, so all clients receive and print the same message.

![Server receives chat](assets/tutorial-2-1-server-receives-message.png)

For example, if client 1 types a message, the server receives it and forwards
it to client 1, client 2, and client 3. The same thing happens if the message is
typed from client 2 or client 3, because all three clients are connected to the
same broadcast channel.

This behavior shows why asynchronous programming is useful for chat
applications. The server can wait for new messages from a client while also
sending broadcast messages to that same client. The `tokio::select!` block lets
the program handle both directions of communication concurrently without
blocking the whole server.

### 2.2. Modifying the WebSocket Port

The original broadcast chat code used port `2000`. For this experiment, I
changed the WebSocket port to `8080`.

Because WebSocket communication needs both a server side and a client side, the
port must be changed in both files:

- In `src/bin/server.rs`, the server binds to `127.0.0.1:8080` using
  `TcpListener::bind`.
- In `src/bin/client.rs`, the client connects to
  `ws://127.0.0.1:8080` using `ClientBuilder::from_uri`.

The WebSocket protocol is defined in the client URI with the `ws://` prefix.
The server itself binds to a TCP socket, then upgrades each accepted TCP
connection into a WebSocket connection with `ServerBuilder::new().accept`.

After both sides use the same port, the application still runs properly. The
server listens on port `8080`, and every client must connect to
`ws://127.0.0.1:8080`. If only one side is changed, the client will fail to
connect because it will try to reach a different port from the one used by the
server.

### 2.3. Small Changes: Add IP and Port

For this experiment, I changed the broadcast message format in
`src/bin/server.rs`. When the server receives a message from a client, it now
creates this message:

```rust
let message = format!("From client {addr}: {text}");
```

The `addr` value contains the IP address and port of the client that sent the
message. The server receives this value from `listener.accept()`, then passes it
to `handle_connection`. Because the server includes `addr` in the broadcasted
text, every connected client can see which client sent the message.

This change is useful because the chat application does not have usernames yet.
The IP address and port become a temporary sender identity, so messages from
different clients can be distinguished in the terminal output.

The sender client shows the typed message and then receives the broadcasted
message with its own IP address and port:

![Client sender with IP and port](assets/tutorial-2-3-client-sender-ip-port.png)

Another client receives the same broadcasted message with the original sender
IP address and port:

![Client receiver with IP and port](assets/tutorial-2-3-client-receiver-ip-port.png)

The server also logs the sender IP address, sender port, and message content:

![Server log with IP and port](assets/tutorial-2-3-server-log-ip-port.png)

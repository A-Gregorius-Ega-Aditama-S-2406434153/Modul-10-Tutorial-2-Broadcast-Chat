# Module 10 - Asynchronous Programming

## Tutorial 2: Broadcast Chat

#### Running One Server and Three Clients

First, run the server in one terminal:

```bash
cargo run --bin server
```

The server will start listening on port `2000`.

![Server after clients connect](assets/server_after_client_is_ran.png)

The screenshot above shows the server after it has accepted three client
connections. Each `New connection from ...` line is printed when one client
successfully connects to the server.

After the server is running, open three other terminals. In each terminal, run
one client:

```bash
cargo run --bin client
```

Each client connects to the WebSocket server at `ws://127.0.0.1:2000`. In this
experiment, I ran one server and three clients at the same time.

Client 1:

![Client 1 connected](assets/client1.png)

Client 2:

![Client 2 connected](assets/img_1.png)

Client 3:

![Client 3 connected](assets/client3.png)

#### What Happens When Text Is Typed

When a client is started, it connects to the chat server and waits for input
from the terminal. The user can type a message and press Enter to send it.

![Client sends chat](assets/client_send_chat.png)

When text is typed in any of the three clients, the server receives the message,
prints the sender address and message content, then sends the message into a
broadcast channel. Every connected client has a receiver subscribed to that
broadcast channel, so all clients receive and print the same message.

![Server receives chat](assets/server_receives_chat.png)

For example, if client 1 types a message, the server receives it and forwards
it to client 1, client 2, and client 3. The same thing happens if the message is
typed from client 2 or client 3, because all three clients are connected to the
same broadcast channel.

This behavior shows why asynchronous programming is useful for chat
applications. The server can wait for new messages from a client while also
sending broadcast messages to that same client. The `tokio::select!` block lets
the program handle both directions of communication concurrently without
blocking the whole server.

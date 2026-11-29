# rust-arbitrage

## Run with Docker Compose

With Docker running, start the Rust server and Coinbase order book viewer from the repository root.

```sh
docker compose up --build
```

Open the [order book viewer](http://127.0.0.1:8081). The [Rust API](http://127.0.0.1:8080/api/coinbase) is also available locally. The viewer fills in once the server receives its first snapshot from Coinbase.

Press Ctrl+C to stop both services. Run `docker compose down` to remove the containers and their network.

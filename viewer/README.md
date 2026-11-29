# Coinbase order-book viewer

From the `rust-arbitrage` repository root, run:

```powershell
go -C viewer run .
```

Open [http://127.0.0.1:8081](http://127.0.0.1:8081). With the Rust order-book API running on its default address, the page displays the current Coinbase book, spread, and depth. It polls the API about twice per second in the visible tab. The book age comes from the Rust API and indicates how old the source snapshot was when it was served.

The viewer uses `GET http://127.0.0.1:8080/api/coinbase?depth=20` by default. It connects to the Rust market-data API and operates independently of the recorder and its JSONL files.

Use `go -C viewer run . -upstream http://127.0.0.1:8080 -listen 127.0.0.1:8081` to override addresses. Go 1.24 or later is required.

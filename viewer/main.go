package main

import (
	"context"
	"embed"
	"encoding/json"
	"errors"
	"flag"
	"io"
	"log"
	"net/http"
	"net/url"
	"strconv"
	"time"
)

//go:embed web/*
var assets embed.FS

type level struct {
	Price    string `json:"price"`
	Quantity string `json:"quantity"`
}

type orderBook struct {
	Exchange string      `json:"exchange"`
	Symbol   string      `json:"symbol"`
	AgeMS    json.Number `json:"age_ms"`
	Bids     []level     `json:"bids"`
	Asks     []level     `json:"asks"`
}

func main() {
	address := flag.String("listen", "127.0.0.1:8081", "viewer listen address")
	upstream := flag.String("upstream", "http://127.0.0.1:8080", "base URL of the rust-arbitrage API")
	flag.Parse()

	base, err := url.Parse(*upstream)
	if err != nil || base.Host == "" || (base.Scheme != "http" && base.Scheme != "https") {
		log.Fatal("-upstream must be an absolute HTTP or HTTPS URL")
	}
	client := &http.Client{Timeout: 2 * time.Second}
	server := &http.Server{
		Addr:              *address,
		Handler:           viewerHandler(client, base.JoinPath("api", "coinbase")),
		ReadHeaderTimeout: 5 * time.Second,
	}
	log.Printf("Coinbase order book viewer: http://%s", *address)
	if err := server.ListenAndServe(); !errors.Is(err, http.ErrServerClosed) {
		log.Fatal(err)
	}
}

func viewerHandler(client *http.Client, endpoint *url.URL) http.Handler {
	mux := http.NewServeMux()
	for route, asset := range map[string]string{
		"GET /{$}":       "web/index.html",
		"GET /app.js":    "web/app.js",
		"GET /style.css": "web/style.css",
	} {
		mux.HandleFunc(route, func(w http.ResponseWriter, r *http.Request) {
			http.ServeFileFS(w, r, assets, asset)
		})
	}
	mux.HandleFunc("GET /api/book", func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Cache-Control", "no-store")
		depth := 20
		if value := r.URL.Query().Get("depth"); value != "" {
			var err error
			depth, err = strconv.Atoi(value)
			if err != nil || depth < 1 || depth > 20 {
				http.Error(w, "Depth must be between 1 and 20.", http.StatusBadRequest)
				return
			}
		}
		book, status := fetchBook(r.Context(), client, endpoint, depth)
		switch status {
		case http.StatusServiceUnavailable:
			http.Error(w, "Waiting for a Coinbase order-book snapshot.", status)
		case http.StatusOK:
			w.Header().Set("Content-Type", "application/json")
			json.NewEncoder(w).Encode(book)
		default:
			http.Error(w, "Could not read the rust-arbitrage order-book API.", status)
		}
	})
	return mux
}

func fetchBook(ctx context.Context, client *http.Client, endpoint *url.URL, depth int) (orderBook, int) {
	var book orderBook
	target := *endpoint
	query := target.Query()
	query.Set("depth", strconv.Itoa(depth))
	target.RawQuery = query.Encode()
	request, err := http.NewRequestWithContext(ctx, http.MethodGet, target.String(), nil)
	if err != nil {
		return book, http.StatusBadGateway
	}
	response, err := client.Do(request)
	if err != nil {
		return book, http.StatusBadGateway
	}
	defer response.Body.Close()
	if response.StatusCode == http.StatusServiceUnavailable {
		return book, http.StatusServiceUnavailable
	}
	if response.StatusCode != http.StatusOK ||
		json.NewDecoder(io.LimitReader(response.Body, 128*1024)).Decode(&book) != nil ||
		book.Exchange != "coinbase" || book.Symbol == "" || book.AgeMS == "" ||
		len(book.Bids) == 0 || len(book.Asks) == 0 {
		return orderBook{}, http.StatusBadGateway
	}
	book.Bids = book.Bids[:min(depth, len(book.Bids))]
	book.Asks = book.Asks[:min(depth, len(book.Asks))]
	return book, http.StatusOK
}

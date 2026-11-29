package main

import (
	"encoding/json"
	"io"
	"net/http"
	"net/http/httptest"
	"net/url"
	"strings"
	"testing"
)

type testTransport func(*http.Request) (*http.Response, error)

func (f testTransport) RoundTrip(r *http.Request) (*http.Response, error) {
	return f(r)
}

func TestViewerUsesRustBookAPIAndLimitsBothSides(t *testing.T) {
	upstream, err := url.Parse("http://127.0.0.1:8080/api/coinbase")
	if err != nil {
		t.Fatal(err)
	}
	status := http.StatusOK
	client := &http.Client{Transport: testTransport(func(r *http.Request) (*http.Response, error) {
		if r.URL.Path != "/api/coinbase" || r.URL.Query().Get("depth") != "1" {
			t.Errorf("unexpected source endpoint: %s", r.URL)
		}
		body := `{"exchange":"coinbase","symbol":"BTC-USD","age_ms":12,
			"bids":[{"price":"100.123456789012345678","quantity":"0.1"},{"price":"99","quantity":"1"}],
			"asks":[{"price":"101","quantity":"0.3"},{"price":"102","quantity":"2"}]}`
		return &http.Response{StatusCode: status, Body: io.NopCloser(strings.NewReader(body))}, nil
	})}
	handler := viewerHandler(client, upstream)

	page := httptest.NewRecorder()
	handler.ServeHTTP(page, httptest.NewRequest(http.MethodGet, "/", nil))
	if page.Code != http.StatusOK || !strings.Contains(page.Body.String(), "Coinbase order book") {
		t.Fatalf("embedded page: %d %s", page.Code, page.Body.String())
	}

	response := httptest.NewRecorder()
	handler.ServeHTTP(response, httptest.NewRequest(http.MethodGet, "/api/book?depth=1", nil))
	var book orderBook
	if err := json.Unmarshal(response.Body.Bytes(), &book); err != nil || response.Code != http.StatusOK {
		t.Fatalf("book response: %d %s, %v", response.Code, response.Body.String(), err)
	}
	if len(book.Bids) != 1 || len(book.Asks) != 1 || book.Bids[0].Price != "100.123456789012345678" || book.AgeMS != "12" {
		t.Fatalf("unexpected book: %+v", book)
	}

	status = http.StatusServiceUnavailable
	response = httptest.NewRecorder()
	handler.ServeHTTP(response, httptest.NewRequest(http.MethodGet, "/api/book?depth=1", nil))
	if response.Code != status || !strings.Contains(response.Body.String(), "Waiting for") {
		t.Fatalf("missing snapshot: %d %s", response.Code, response.Body.String())
	}
}
